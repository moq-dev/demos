set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

# List available recipes.
default:
    @just --list

# Install JS workspace dependencies.
install:
    bun install

# Run all offline checks (Rust, JS/TS, Python, CARLA C/C++/shell tests).
check:
    just check-rs
    just check-js
    just check-carla

# Full CI gate: checks + web builds.
ci: check build

# Auto-fix formatting and lint issues.
fix:
    bunx biome check --write .
    cargo fmt
    cd carla/bridge && cargo fmt

# Build all web apps and components.
build:
    bun run --cwd boy/web build
    bun run --cwd carla/web build
    bun run --cwd world/web build
    bun run --cwd pointcloud/web build
    bun run --cwd hang/app build
    bun run --cwd sites build
    bun run --cwd voice build

# Rust workspace + CARLA bridge checks.
check-rs:
    cargo fmt --check
    cargo clippy --workspace --features openh264 --all-targets -- -D warnings
    cargo test --workspace --features openh264
    just carla-bridge-check
    if [[ "$(uname -s)" == Linux ]]; then just fleet-bridge-check; fi

# JS/TS typecheck, tests, and formatting/lint.
check-js:
    bun run --cwd shared/ui check
    bun run --cwd shared/ui test
    bun run --cwd boy/web check
    bun run --cwd boy/web test
    bun run --cwd carla/web check
    bun run --cwd carla/web test
    bun run --cwd world/web check
    bun run --cwd world/web test
    bun run --cwd pointcloud/web check
    bun run --cwd pointcloud/web test
    bun run --cwd hang/app check
    bun run --cwd hang/app test
    bun run --cwd sites check
    bun run --cwd sites test
    bun run --cwd voice check
    bun run --cwd voice test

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
    shellcheck ./*.sh
    ./sources.test.sh
    ./preflight.test.sh
    ./patches.test.sh
    ./plugin.test.sh

[working-directory("carla/bridge")]
carla-bridge-check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

[working-directory("carla/bridge")]
carla-bridge-gpu:
    ./gpu.sh cargo test --locked --test gpu -- --ignored

[working-directory("carla/sim")]
carla-sim-check:
    shellcheck -x ./*.sh systemd/*.sh ../../shared/python/*.sh ../../shared/python/systemd/*.sh
    pytest -q
    ./python.test.sh
    ./server.test.sh
    ./systemd/install-user-service.test.sh
    ../bridge/gpu.test.sh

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

[working-directory("boy/web")]
boy-deploy:
    bun wrangler deploy

# Run browser tests in the Chromium shell when the build shell omits it.
_smoke directory script:
    if [[ -n "${PLAYWRIGHT_BROWSERS_PATH:-}" ]]; then \
        bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    else \
        nix develop .#smoke --command bun run --cwd {{ quote(directory) }} {{ quote(script) }}; \
    fi

# --- MoQ World ---

# Build the producer with the default Rust toolchain before entering the Chromium shell.
world-smoke:
    cargo build --bin moq-world --features openh264
    just _smoke world/web smoke

world-producer url='http://localhost:4443' *args:
    cargo run --release --bin moq-world --features openh264 -- --connect "{{ url }}" {{ args }}

[working-directory("world/web")]
world-web url='http://localhost:4443':
    VITE_RELAY_URL="{{ url }}" bun --bun vite --open

# --- MoQ Point Cloud ---

pointcloud-producer url='http://localhost:4443' *args:
    cargo run --release --bin moq-pointcloud -- --connect "{{ url }}" {{ args }}

[working-directory("pointcloud/web")]
pointcloud-web url='http://localhost:4443':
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

[working-directory("hang/app")]
hang-deploy:
    bun run build
    bun wrangler deploy --env live

# --- moq.pub & moq.watch ---

[working-directory("sites")]
pub-dev:
    bun run dev:pub

[working-directory("sites")]
watch-dev:
    bun run dev:watch

[working-directory("sites")]
sites-build mode="staging":
    bun run "build:{{ mode }}"

[working-directory("sites")]
sites-deploy mode="staging":
    bun run "build:{{ mode }}"
    bun wrangler deploy --config pub/wrangler.jsonc --env "{{ mode }}"
    bun wrangler deploy --config watch/wrangler.jsonc --env "{{ mode }}"


# --- Fleet bridge gate ---

[working-directory("fleet/bridge")]
fleet-bridge-check:
    if [[ "$(uname -s)" == Linux ]]; then cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; else echo 'fleet bridge checks require Linux'; fi

[working-directory("fleet/bridge")]
fleet-bridge-gpu:
    if [[ "$(uname -s)" == Linux ]]; then cargo test -- --ignored; else echo 'fleet bridge GPU checks require Linux'; fi
