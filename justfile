set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

# List available recipes.
default:
    @just --list

# Install JS workspace dependencies.
install:
    bun install

_check-js-deps:
    @[[ -x node_modules/.bin/tsc && -x node_modules/.bin/biome ]] || { echo "missing JS dependencies; run 'just install'" >&2; exit 1; }

# Check Rust, Rattle, JS/TS, Python and CARLA C/C++/shell tests.
check: _check-js-deps
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    run_job pre-push .githooks/pre-push.test.sh
    if command -v quest >/dev/null; then run_job quest quest check; fi
    run_job shellcheck bash -euo pipefail -c \
        'shellcheck -x shared/upload-version*.sh shared/build.sh shared/jobs.sh shared/jobs.test.sh .githooks/{pre-push,docs-only,pre-push.test.sh} stage/run/*.sh stage/systemd/install-user-service.sh && (cd sites && shellcheck -x build.sh)'
    run_job upload-version shared/upload-version.test.sh
    run_job jobs-test shared/jobs.test.sh
    run_job invariants just check-invariants
    run_group rattle env CHECK_RATTLE_SKIP_PUBLISHED=1 just check-rattle
    run_job rust just _check-rs-workspace
    run_job gpu-bridge just gpu-bridge-check
    run_job fleet-bridge just fleet-bridge-check
    run_group carla just check-carla
    run_group fleet just fleet-sim-check
    run_group stage just check-stage
    if [[ -n ${CI_OVERLAP_BUILD:-} ]]; then
        run_group js bash -euo pipefail -c 'just check-js && just build'
    else
        run_group js just check-js
    fi
    finish_jobs

# Offline MuJoCo stage protocol, geometry, lease, and demand checks.
check-stage:
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    run_job ruff-check env PYTHONPATH=stage/mujoco ruff check stage/mujoco/moq_stage_mujoco stage/mujoco/tests
    run_job ruff-format env PYTHONPATH=stage/mujoco ruff format --check stage/mujoco/moq_stage_mujoco stage/mujoco/tests
    run_job pyright env PYTHONPATH=stage/mujoco pyright stage/mujoco/moq_stage_mujoco
    run_job pytest env PYTHONPATH=stage/mujoco python -m pytest -q stage/mujoco/tests
    finish_jobs

# Prove the Rust, Python and TypeScript Stage codecs agree on one generated corpus.
# Its features match check-rs, so both share one build.
stage-differential:
    cargo build --quiet --workspace --features openh264 --example stage_wire_peer
    PYTHONPATH=stage/mujoco STAGE_WIRE_PEER="${CARGO_TARGET_DIR:-target}/debug/examples/stage_wire_peer" \
        bun stage/web/differential.ts

# Run every wire property suite with a larger budget than just ci, plus stage-differential, which just ci skips.
fuzz-wire cases="10000" seed="2": _check-js-deps
    #!/usr/bin/env bash
    set -euo pipefail
    export FUZZ_CASES={{ quote(cases) }} FUZZ_SEED={{ quote(seed) }}
    export PROPTEST_CASES=$FUZZ_CASES PROPTEST_RNG_SEED=$FUZZ_SEED
    source shared/jobs.sh
    run_job rust cargo test -p moq-demos-common -p moq-stage-godot -p moq-fleet-worker
    run_job python env PYTHONPATH=stage/mujoco python -m pytest -q stage/mujoco/tests/test_wire_fuzz.py
    run_job differential just stage-differential
    # Bun fails any test over five seconds by default.
    run_job web bun test --only-failures --timeout 3600000 \
        ./stage/web/src/fuzz.test.ts ./fleet/web/src/wire.test.ts
    finish_jobs

# Include native simulation and in-process MoQ demand tests skipped by just ci.
stage-mujoco-test:
    PYTHONPATH=stage/mujoco UV_PYTHON_PREFERENCE=managed uv run --isolated --no-project --python 3.12 \
        --with-editable ./stage/mujoco --with pytest --with hypothesis python -m pytest -q stage/mujoco/tests

stage-mujoco-venv *args:
    shared/python/venv.sh stage/mujoco {{ args }}

stage-mujoco *args:
    shared/python/python.sh stage/mujoco stage-mujoco -m moq_stage_mujoco {{ args }}

# --- Live CPU Stage ---

[positional-arguments]
stage action="default" *args:
    @just "stage-{{ action }}" "${@:2}"

# Build and execute the pinned OCI closure without network, GPU, or display.
stage-image:
    $(nix build --accept-flake-config --no-link --print-out-paths .#stage-image) | podman load
    podman run --rm --network none --entrypoint stage-sanity localhost/moq-stage-mujoco:latest

stage-headless:
    nix build --accept-flake-config --no-link --print-build-logs .#stage-headless

# Exercise a deployed viewer and relay. The URL is the viewer page, with an
# optional `url=` query parameter selecting its relay.
stage-remote-smoke url:
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then bun run --cwd stage/web remote-smoke.ts {{ quote(url) }}; else nix develop --accept-flake-config .#smoke --command bun run --cwd stage/web remote-smoke.ts {{ quote(url) }}; fi

# Full CI gate: checks + web builds. Cache only an unchanged clean checkout.
ci mode="offline":
    #!/usr/bin/env bash
    set -euo pipefail
    stamp=$(git rev-parse --git-dir)/ci-passed-head
    rm -f "$stamp"
    start_head=$(git rev-parse HEAD)
    status=$(git status --porcelain --untracked-files=all)
    # Consumer and release both inspect their own exact tarballs before use.
    case {{ quote(mode) }} in
        offline) pack=(just check-pack) ;;
        consumer) pack=(just check-pack-consumer) ;;
        release) pack=(bun shared/release.ts) ;;
        *) echo "Unknown CI mode" >&2; exit 2 ;;
    esac
    CI_OVERLAP_BUILD=1 just check
    "${pack[@]}"
    if [[ -z "$status" && "$(git rev-parse HEAD)" == "$start_head" ]]; then
        status=$(git status --porcelain --untracked-files=all)
        if [[ -z "$status" ]]; then
            echo "$start_head {{ mode }}" > "$stamp"
        fi
    fi

# Auto-fix formatting and lint issues.
fix:
    bunx biome check --write .
    cargo fmt
    cd shared/gpu-bridge && cargo fmt
    ruff format stage/mujoco/moq_stage_mujoco stage/mujoco/tests fleet/run
    snek fmt rattle

# Build all web apps and components.
build: _check-js-deps
    bun run build

# Inspect the npm tarballs offline. Pass --tarballs DIR to verify an existing release set.
[positional-arguments]
check-pack *args: _check-js-deps
    bun shared/pack-smoke.ts "$@"

# Install those tarballs in a fresh npm project and exercise the browser, Vite and Worker entries.
[positional-arguments]
check-pack-consumer *args: _check-js-deps
    bun shared/pack-smoke.ts --consumer "$@"

# Run the complete pre-publish gate, then pack and validate the npm embeds.
# Publishing remains a dry run unless DRY_RUN=false is set by the protected
# release workflow.
release-js: _check-js-deps
    just ci release

# Check every proof and MIR record, then compare the exact Rust used by offline Cargo and Nix.
check-rattle:
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    if [[ -z ${CHECK_RATTLE_SKIP_PUBLISHED:-} ]]; then
        run_job published bun shared/invariants/published.ts
    fi
    case "$(uname -sm)" in
        "Linux x86_64"|"Linux aarch64"|"Darwin arm64")
            # A fresh host, such as a CI runner, lacks the pinned compiler (450 MB).
            run_job toolchain snek toolchain
            proving=1 ;;
        *)
            command -v snek >/dev/null || {
                echo "Install snek for MIR verification or run just check-rattle on x86-64/ARM64 Linux or ARM64 macOS." >&2
                finish_jobs || true
                exit 1
            }
            run_job fetch snek fetch
            proving=0 ;;
    esac
    if ! wait_all_jobs; then
        finish_jobs
    fi
    programs=$(snek list)
    if ((proving)); then
        run_job fmt snek fmt --check rattle
        run_job prove snek prove --check
        # Proving fills the host's MIR store, which emit reads. A fresh CI runner has none.
        if ! wait_all_jobs; then
            finish_jobs
        fi
    fi
    while read -r crate; do
        # An empty list leaves one blank line, whose emit fails rather than checking nothing.
        run_job "emit-$crate" bash -euo pipefail -c \
            'rm -rf ".tmp/generated/$1" && snek rs emit "$1" && diff -ru "rattle/$1/generated" ".tmp/generated/$1"' _ "$crate"
    done <<< "$programs"
    finish_jobs

# Refresh the MIR records and their checked-in Rust translations. Publish with snek upload.
prove:
    #!/usr/bin/env bash
    set -euo pipefail
    bun shared/invariants/published.ts
    snek toolchain
    snek prove --write
    programs=$(snek list)
    while read -r crate; do
        rm -rf "rattle/$crate/generated"
        snek rs emit "$crate" --out "rattle/$crate/generated"
    done <<< "$programs"

_check-rs-workspace:
    cargo fmt --check
    cargo clippy --workspace --features openh264 --all-targets -- -D warnings
    cargo test --workspace --features openh264
    if [[ "$(uname -s)" == Linux ]]; then cargo test --workspace --features openh264 --test worker -- --ignored --exact browser_admission; fi

# Rust workspace + shared GPU bridge checks.
check-rs:
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    run_job rust just _check-rs-workspace
    run_job gpu-bridge just gpu-bridge-check
    run_job fleet-bridge just fleet-bridge-check
    finish_jobs

# Published-moq dependency guard, and proof that it and the clock lint refuse violations.
check-invariants: _check-js-deps
    bun shared/invariants/published.ts
    bun shared/invariants/hygiene.ts
    bunx tsc -p shared/invariants/tsconfig.json
    bun test --only-failures --isolate shared/invariants

# JS/TS typecheck, tests, and formatting/lint.
check-js: _check-js-deps
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    hang_tests=$(bun -e 'const s = (await Bun.file("hang/app/package.json").json()).scripts?.test; if (typeof s !== "string" || !s.trim()) throw new Error("hang/app/package.json scripts.test is missing or empty"); for (const part of s.split(/\s*&&\s*/)) { const cmd = part.trim(); if (cmd) console.log(cmd); }')
    if [[ -z $hang_tests ]]; then
        echo "hang/app test discovery produced no commands" >&2
        exit 1
    fi
    run_job biome bunx biome check .
    run_job package-typecheck bunx tsc -p shared/tsconfig.json
    run_job package-test bun test --only-failures shared/package.test.ts shared/release.test.ts
    run_job shared-typecheck bunx tsc -p shared/test/tsconfig.json
    run_job shared-contract bun test --only-failures --isolate shared/test/*.test.ts
    run_job stage-typecheck bunx tsc -p stage/fixtures/tsconfig.json
    run_job stage bun test stage/fixtures/verify.test.ts
    for pkg in shared/ui boy/web carla/web fleet/web stage/web hang/app sites voice gallery; do
        run_job "$pkg check" bun run --cwd "$pkg" check
        if [[ $pkg == hang/app ]]; then
            while IFS= read -r cmd; do
                [[ -n $cmd ]] || continue
                run_job "hang/app $cmd" bash -euo pipefail -c 'cd hang/app && eval "$1"' _ "$cmd"
            done <<< "$hang_tests"
        else
            run_job "$pkg test" bun run --cwd "$pkg" test
        fi
    done
    finish_jobs

# Offline CARLA checks (build scripts, plugin tests, sim tests, bridge).
check-carla:
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    run_group build just carla-build-check
    run_group sim just carla-sim-check
    finish_jobs

# --- CARLA ---

carla action="default" *args:
    @just "carla-{{ action }}" {{ args }}

[working-directory("carla/build")]
carla-build *args:
    ./build.sh {{ args }}

[working-directory("carla/build")]
carla-build-check:
    #!/usr/bin/env bash
    set -euo pipefail
    source ../../shared/jobs.sh
    run_job shellcheck shellcheck -x ./*.sh
    run_job sources ./sources.test.sh
    run_job preflight ./preflight.test.sh
    run_job patches ./patches.test.sh
    run_group plugin ./plugin.test.sh
    finish_jobs

[working-directory("shared/gpu-bridge")]
gpu-bridge-check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Check the pure-Rust FFI config, lease and protocol tests for undefined behavior. Not part of just ci.
[working-directory("shared/gpu-bridge")]
gpu-bridge-miri:
    MIRIFLAGS="${MIRIFLAGS:--Zmiri-disable-isolation}" CARGO_TARGET_DIR=target/miri \
        nix develop --accept-flake-config ../..#miri --command cargo miri test --locked --lib --no-default-features -- \
        protocol:: capacity:: ffi::model:: --skip ffi::model::lifecycle_matches_its_model

[working-directory("shared/gpu-bridge")]
gpu-bridge-gpu:
    ./gpu.sh cargo test --locked --test gpu -- --ignored

[working-directory("carla/sim")]
carla-sim-check:
    #!/usr/bin/env bash
    set -euo pipefail
    source ../../shared/jobs.sh
    run_job shellcheck shellcheck -x ./*.sh systemd/*.sh ../../shared/python/*.sh ../../shared/python/systemd/*.sh
    run_job pytest pytest -q
    run_job python ./python.test.sh
    run_job server ./server.test.sh
    run_job systemd ./systemd/install-user-service.test.sh
    run_job gpu ../../shared/gpu-bridge/gpu.test.sh
    finish_jobs

[working-directory("carla/sim")]
carla-venv:
    ./venv.sh

[working-directory("carla/sim")]
carla-server:
    ./server.sh

[working-directory("carla/sim")]
carla-cdi:
    ./cdi.sh

[working-directory("carla/sim")]
carla-worker *args:
    @./python.sh -m moq_carla_sim.main {{ args }}

[working-directory("carla/sim")]
carla-park *args:
    @./python.sh -m moq_carla_sim.park {{ args }}

[working-directory("carla/sim")]
carla-benchmark *args:
    @./python.sh -m moq_carla_sim.benchmark {{ args }}

[working-directory("carla/sim")]
carla-map *args:
    @./python.sh -m moq_carla_sim.roadmap --out ../web/src/maps {{ args }}

[working-directory("carla/sim")]
carla-service-install:
    ./systemd/install-user-service.sh

carla-service-enable:
    systemctl --user enable --now carla-worker.service

carla-service-disable:
    systemctl --user disable --now carla-worker.service carla-sim.service

carla-service-status:
    systemctl --user status carla-worker.service carla-sim.service

carla-service-logs:
    journalctl --user -u carla-worker.service -u carla-sim.service -f

[working-directory("carla/web")]
carla-web url='http://localhost:4443':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

[private]
carla-wait-port host port tries="60":
    #!/usr/bin/env bash
    set -euo pipefail
    for _ in $(seq 1 {{ tries }}); do
        if (exec 3<>/dev/tcp/{{ host }}/{{ port }}) 2>/dev/null; then
            exit 0
        fi
        sleep 0.5
    done
    echo "timed out waiting for {{ host }}:{{ port }}" >&2
    exit 1

# --- MoQ Boy ---

[working-directory("boy/web")]
boy-web url='http://localhost:4443':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

boy-start rom url='http://localhost:4443' *args:
    cargo run --bin moq-boy --features openh264 -- --connect "{{ url }}" --rom "{{ rom }}" --location localhost {{ args }}

boy-deploy:
    nix develop --accept-flake-config .#web --command wrangler deploy --cwd boy/web

# Play a generated test ROM from headless Chromium through a private relay.
boy-smoke: (_smoke-build "moq-boy")
    just _smoke boy/web smoke

# Run browser tests in the Chromium shell when the build shell omits it.
_smoke directory script:
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then \
        bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    else \
        nix develop --accept-flake-config .#smoke --command bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    fi

# Run every live smoke: headless Chromium against real producers and private relays. JOBS caps how many run at once.
smoke: (_smoke-suite "all")

# CI runs hang-test-media on a separate runner.
smoke-fast: (_smoke-suite "fast")

_smoke-suite suite: _check-js-deps (_smoke-build "moq-boy")
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then \
        just _smoke-pool {{ quote(suite) }}; \
    else \
        nix develop --accept-flake-config .#smoke --command just _smoke-pool {{ quote(suite) }}; \
    fi

# Build producers with the default Rust toolchain before entering the Chromium shell.
_smoke-build +bins:
    cargo build --features openh264 {{ prepend("--bin ", bins) }}

_smoke-pool suite:
    #!/usr/bin/env bash
    set -euo pipefail
    # Keep default browser/SwiftShader concurrency bounded to 5 unless JOBS is set explicitly.
    JOBS=${JOBS:-5}
    source shared/jobs.sh
    # Every relay, producer and Vite server otherwise starts a worker per core, which on a large host
    # adds up to thousands of threads and exhausts a session's task limit.
    export TOKIO_WORKER_THREADS=${TOKIO_WORKER_THREADS:-4} RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-4}
    if [[ {{ quote(suite) }} == all ]]; then
        run_job hang-media just hang-test-media
        # On small hosts, give SwiftShader and the codecs the whole CPU budget.
        if ((JOBS <= 2)); then wait_job; fi
    fi
    run_job stage just stage-smoke
    run_job hang just hang-smoke
    run_job voice just voice-smoke
    run_job boy just _smoke boy/web smoke
    run_job sites just sites-smoke
    run_job gallery just _smoke gallery smoke:local
    run_job fleet-layout just _smoke fleet/web layout.ts
    finish_jobs

# --- Stage Godot ---

# Smoke-test a local relay, or pass --serve to leave the scene running.
[positional-arguments]
stage-godot *args:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -p moq-stage-godot --bin moq-stage-godot --example stage_probe
    if [[ -z "${GODOT_BIN:-}" ]] && ! command -v godot >/dev/null; then
        export GODOT_BIN
        GODOT_BIN=$(nix build --accept-flake-config --no-link --print-out-paths .#stage-godot)/bin/godot
    fi
    exec python3 stage/godot/run.py "$@"

# Headless Chromium smoke against the local Stage fixture shell.
stage-smoke:
    just _smoke stage/web smoke

[working-directory("stage/web")]
stage-web url='http://localhost:4443':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

# --- hang.live ---

hang-test-media:
    just _smoke hang/app test:media

hang-smoke:
    just _smoke hang/app test/local.ts

[working-directory("hang/app")]
hang-dev:
    bunx --bun vite dev

[working-directory("hang/app")]
hang-build:
    bun run build

# Escape hatch: deploys straight to live, skipping the preview-URL smoke in deploy-hang.yml.
hang-deploy: hang-build
    nix develop --accept-flake-config .#web --command wrangler deploy --cwd hang/app --env live

# --- Voice AI ---

# Call a synthetic agent from headless Chromium through a private authenticated relay.
voice-smoke:
    just _smoke voice smoke

# --- moq.pub & moq.watch ---

# Publish from a local moq.pub and play it on a local moq.watch through a private relay.
sites-smoke:
    just _smoke sites smoke:local

[working-directory("sites")]
pub-dev:
    bun run dev:pub

[working-directory("sites")]
watch-dev:
    bun run dev:watch

[working-directory("sites")]
sites-build mode="staging":
    bun run "build:{{ mode }}"

# Escape hatch: deploys straight to 100%, skipping the preview-URL smoke in deploy-sites.yml.
sites-deploy mode="staging": (sites-build mode)
    nix develop --accept-flake-config .#web --command wrangler deploy --cwd sites --config pub/wrangler.jsonc --env "{{ mode }}"
    nix develop --accept-flake-config .#web --command wrangler deploy --cwd sites --config watch/wrangler.jsonc --env "{{ mode }}"


# --- demo.moq.dev ---

# Open every page of a local demo.moq.dev, with a real game, through a private relay.
gallery-smoke: (_smoke-build "moq-boy")
    just _smoke gallery smoke:local

# Dev server on the live demos, or on the relay in VITE_RELAY_URL.
[working-directory("gallery")]
gallery-dev:
    bun run dev

[working-directory("gallery")]
gallery-build:
    bun run build

# Escape hatch: deploys straight to live, skipping the preview-URL smoke in deploy-gallery.yml.
gallery-deploy: gallery-build
    nix develop --accept-flake-config .#web --command wrangler deploy --cwd gallery --env live

# Offline Godot bridge module and patch preflight. This deliberately has no
# Godot or GPU dependency, so it remains part of just ci on every host.
fleet-bridge-check:
    ./fleet/build/preflight.test.sh

fleet-sim-check:
    #!/usr/bin/env bash
    set -euo pipefail
    source shared/jobs.sh
    run_job contract python3 fleet/sim/tests/contract_test.py
    run_job ruff-check ruff check fleet/run
    run_job ruff-format ruff format --check fleet/run
    run_job shellcheck shellcheck -x fleet/systemd/*.sh
    run_job systemd fleet/systemd/install-user-service.test.sh
    finish_jobs

# Godot Forward+ handle and synchronization probe, on the packaged engine.
[working-directory("shared/gpu-bridge")]
fleet-bridge-gpu:
    if [[ -z "${GODOT_BIN:-}" ]]; then \
        exec nix develop --accept-flake-config ../..#fleet --command just fleet-bridge-gpu; \
    fi; \
    ./gpu.sh ./godot-probe.sh; \
    ./gpu.sh cargo test --locked --test gpu -- --ignored

fleet action="default" *args:
    @just "fleet-{{ action }}" {{ args }}

_fleet *args:
    nix run --accept-flake-config .#fleet -- {{ args }}

# Build the pinned engine and check the scene in the Nix sandbox, without a GPU or display.
fleet-headless:
    nix build --accept-flake-config --no-link --print-build-logs .#fleet-headless

# Run the fleet against a relay on http://127.0.0.1:4453. Watch it with `just fleet web`.
fleet-dev:
    @just _fleet --local

# Run the fleet, publishing to $MOQ_URL.
fleet-worker:
    @just _fleet

[working-directory("fleet/web")]
fleet-web url='http://127.0.0.1:4453':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

# Pilot each kind of agent from headless Chromium, on a Linux GPU host.
fleet-smoke:
    just _fleet --local -- just _smoke fleet/web smoke

# Check the viewer's narrow and touch layouts in Chromium. This needs no fleet, relay or GPU.
fleet-layout-smoke: _check-js-deps
    just _smoke fleet/web layout.ts

# Check a running Fleet relay without killing or parking its supervisor.
fleet-remote-smoke url:
    FLEET_URL={{ quote(url) }} just _smoke fleet/web remote-smoke.ts

# Measure 14 cameras and 11 LiDAR tracks, with a browser watching, on a Linux GPU host.
fleet-acceptance *args:
    FLEET_SCRIPT=acceptance just _fleet {{ args }} -- just _smoke fleet/web latency.ts

# Load the appliance into Podman, then check the scene in it with no network, GPU or display.
fleet-image:
    $(nix build --accept-flake-config --no-link --print-out-paths .#fleet-image) | podman load
    podman run --rm --network none --entrypoint fleet-sanity localhost/moq-fleet:latest

fleet-service-install:
    ./fleet/systemd/install-user-service.sh

fleet-service-enable:
    systemctl --user enable --now fleet-worker.service

fleet-service-disable:
    systemctl --user disable --now fleet-worker.service

fleet-service-status:
    systemctl --user status fleet-worker.service

fleet-service-logs:
    journalctl --user -u fleet-worker.service -f
