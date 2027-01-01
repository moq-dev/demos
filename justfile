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
    .githooks/pre-push.test.sh
    shellcheck -x shared/upload-version*.sh shared/build.sh shared/jobs.sh .githooks/{pre-push,docs-only,pre-push.test.sh} stage/run/*.sh stage/systemd/install-user-service.sh
    (cd sites && shellcheck -x build.sh)
    shared/upload-version.test.sh
    source shared/jobs.sh
    # Divide the budget between Rust, plugin compiles and JS. Below three
    # slots the pool also serializes groups as needed.
    carla=$((JOBS >= 5 ? 2 : 1))
    js=$((JOBS - carla - 1))
    run_job invariants just check-invariants
    run_job rattle just check-rattle
    run_job rust just check-rs
    run_job carla env JOBS="$carla" just check-carla
    run_job fleet just fleet-sim-check
    run_job js env JOBS=$((js > 0 ? js : 1)) just check-js
    run_job stage just check-stage
    finish_jobs

# Offline MuJoCo stage protocol, geometry, lease, and demand checks.
check-stage:
    PYTHONPATH=stage/mujoco ruff check stage/mujoco/moq_stage_mujoco stage/mujoco/tests
    PYTHONPATH=stage/mujoco ruff format --check stage/mujoco/moq_stage_mujoco stage/mujoco/tests
    PYTHONPATH=stage/mujoco pyright stage/mujoco/moq_stage_mujoco
    PYTHONPATH=stage/mujoco python -m pytest -q stage/mujoco/tests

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
    run_job rust cargo test -p moq-demos-common -p moq-stage-godot -p moq-pointcloud -p moq-fleet-worker
    run_job python env PYTHONPATH=stage/mujoco python -m pytest -q stage/mujoco/tests/test_wire_fuzz.py
    run_job differential just stage-differential
    # Bun fails any test over five seconds by default.
    run_job web bun test --only-failures --timeout 3600000 \
        ./stage/web/src/fuzz.test.ts ./pointcloud/web/src/fuzz.test.ts ./fleet/web/src/wire.test.ts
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
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then bun run --cwd stage/web remote-smoke.ts {{ quote(url) }}; else nix develop .#smoke --command bun run --cwd stage/web remote-smoke.ts {{ quote(url) }}; fi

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
    just check
    just build
    "${pack[@]}"
    if [[ -z "$status" && "$(git rev-parse HEAD)" == "$start_head" ]]; then
        status=$(git status --porcelain --untracked-files=all)
        if [[ -z "$status" ]]; then
            echo "$start_head" > "$stamp"
        fi
    fi

# Auto-fix formatting and lint issues.
fix:
    snek fmt rattle
    bunx biome check --write .
    cargo fmt
    cd shared/gpu-bridge && cargo fmt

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
    bun shared/invariants/published.ts
    case "$(uname -sm)" in
        "Linux x86_64"|"Linux aarch64"|"Darwin arm64")
            snek fmt --check rattle
            snek prove --check ;;
        *)
            command -v snek >/dev/null || {
                echo "Install snek for MIR verification or run just check-rattle on x86-64/ARM64 Linux or ARM64 macOS." >&2
                exit 1
            }
            snek fetch ;;
    esac
    programs=$(snek list)
    while read -r crate; do
        snek rs emit "$crate"
        diff -ru "rattle/$crate/generated" ".tmp/generated/$crate"
    done <<< "$programs"

# Refresh the MIR records and their checked-in Rust translations. Publish with snek upload.
prove:
    #!/usr/bin/env bash
    set -euo pipefail
    bun shared/invariants/published.ts
    snek prove --write
    programs=$(snek list)
    while read -r crate; do
        snek rs emit "$crate" --out "rattle/$crate/generated"
    done <<< "$programs"

# Rust workspace + shared GPU bridge checks.
check-rs:
    cargo fmt --check
    cargo clippy --workspace --features openh264 --all-targets -- -D warnings
    cargo test --workspace --features openh264
    if [[ "$(uname -s)" == Linux ]]; then cargo test --workspace --features openh264 --test worker -- --ignored --exact browser_admission; fi
    just gpu-bridge-check
    just fleet-bridge-check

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
    run_job biome bunx biome check .
    run_job package-typecheck bunx tsc -p shared/tsconfig.json
    run_job package-test bun test --only-failures shared/package.test.ts shared/release.test.ts
    run_job shared-typecheck bunx tsc -p shared/test/tsconfig.json
    run_job shared-contract bun test --only-failures --isolate shared/test/*.test.ts
    run_job stage-typecheck bunx tsc -p stage/fixtures/tsconfig.json
    run_job stage bun test stage/fixtures/verify.test.ts
    for pkg in shared/ui boy/web carla/web pointcloud/web fleet/web stage/web hang/app sites voice gallery; do
        run_job "$pkg check" bun run --cwd "$pkg" check
        run_job "$pkg test" bun run --cwd "$pkg" test
    done
    finish_jobs

# Offline CARLA checks (build scripts, plugin tests, sim tests, bridge).
check-carla:
    just carla-build-check
    just carla-sim-check

# --- CARLA ---

carla action="default" *args:
    @just "carla-{{ action }}" {{ args }}

[working-directory("carla/build")]
carla-build *args:
    ./build.sh {{ args }}

[working-directory("carla/build")]
carla-build-check:
    shellcheck -x ./*.sh
    ./sources.test.sh
    ./preflight.test.sh
    ./patches.test.sh
    ./plugin.test.sh

[working-directory("shared/gpu-bridge")]
gpu-bridge-check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Check the pure-Rust FFI config, lease and protocol tests for undefined behavior. Not part of just ci.
[working-directory("shared/gpu-bridge")]
gpu-bridge-miri:
    MIRIFLAGS="${MIRIFLAGS:--Zmiri-disable-isolation}" CARGO_TARGET_DIR=target/miri \
        nix develop ../..#miri --command cargo miri test --locked --lib --no-default-features -- \
        protocol:: capacity:: ffi::model:: --skip ffi::model::lifecycle_matches_its_model

[working-directory("shared/gpu-bridge")]
gpu-bridge-gpu:
    ./gpu.sh cargo test --locked --test gpu -- --ignored

[working-directory("carla/sim")]
carla-sim-check:
    shellcheck -x ./*.sh systemd/*.sh ../../shared/python/*.sh ../../shared/python/systemd/*.sh
    pytest -q
    ./python.test.sh
    ./server.test.sh
    ./systemd/install-user-service.test.sh
    ../../shared/gpu-bridge/gpu.test.sh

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
    nix develop .#web --command wrangler deploy --cwd boy/web

# Play a generated test ROM from headless Chromium through a private relay.
boy-smoke: (_smoke-build "moq-boy")
    just _smoke boy/web smoke

# Run browser tests in the Chromium shell when the build shell omits it.
_smoke directory script:
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then \
        bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    else \
        nix develop .#smoke --command bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    fi

# Run every live smoke: headless Chromium against real producers and private relays. JOBS caps how many run at once.
smoke: (_smoke-suite "all")

# CI runs hang-test-media on a separate runner.
smoke-fast: (_smoke-suite "fast")

_smoke-suite suite: _check-js-deps (_smoke-build "moq-pointcloud" "moq-boy")
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then \
        just _smoke-pool {{ quote(suite) }}; \
    else \
        nix develop .#smoke --command just _smoke-pool {{ quote(suite) }}; \
    fi

# Build producers with the default Rust toolchain before entering the Chromium shell.
_smoke-build +bins:
    cargo build --features openh264 {{ prepend("--bin ", bins) }}

_smoke-pool suite:
    #!/usr/bin/env bash
    set -euo pipefail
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
    run_job pointcloud just _smoke pointcloud/web smoke
    run_job boy just _smoke boy/web smoke
    run_job sites just sites-smoke
    run_job gallery just _smoke gallery smoke:local
    run_job fleet-layout just _smoke fleet/web layout.ts
    finish_jobs

# --- MoQ Point Cloud ---

pointcloud-producer url='http://localhost:4443' *args:
    cargo run --release --bin moq-pointcloud -- --connect "{{ url }}" {{ args }}

# Explore a live scene from headless Chromium through a private relay.
pointcloud-smoke: (_smoke-build "moq-pointcloud")
    just _smoke pointcloud/web smoke

# --- Stage Godot ---

# Smoke-test a local relay, or pass --serve to leave the scene running.
[positional-arguments]
stage-godot *args:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -p moq-stage-godot --bin moq-stage-godot --example stage_probe
    if [[ -z "${GODOT_BIN:-}" ]] && ! command -v godot >/dev/null; then
        export GODOT_BIN
        GODOT_BIN=$(nix build --no-link --print-out-paths 'github:NixOS/nixpkgs/0239e8531fa85b5e6c75eb4bac462c20a9aae230#godot^out')/bin/godot
    fi
    exec python3 stage/godot/run.py "$@"

[working-directory("pointcloud/web")]
pointcloud-web url='http://localhost:4443':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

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
    nix develop .#web --command wrangler deploy --cwd hang/app --env live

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
    nix develop .#web --command wrangler deploy --cwd sites --config pub/wrangler.jsonc --env "{{ mode }}"
    nix develop .#web --command wrangler deploy --cwd sites --config watch/wrangler.jsonc --env "{{ mode }}"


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
    nix develop .#web --command wrangler deploy --cwd gallery --env live

# Offline Godot bridge module and patch preflight. This deliberately has no
# Godot or GPU dependency, so it remains part of just ci on every host.
fleet-bridge-check:
    ./fleet/build/preflight.test.sh

fleet-sim-check:
    python3 fleet/sim/tests/contract_test.py
    ruff check fleet/run
    ruff format --check fleet/run
    shellcheck -x fleet/systemd/*.sh
    fleet/systemd/install-user-service.test.sh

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
