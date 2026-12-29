# [S] Remove hardcoded dev ports, coarse CARLA build lock, and per-test Chromium restarts

## Goal

Unblock running multiple concurrent agent sessions on the same shared host without port collisions, killed simulator containers, coarse CARLA build lock contention, SwiftShader Chromium CPU/RAM spikes, or timing-sensitive test sleeps.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Make local Vite/relay/auth ports overridable (no hard `strictPort: true` failure), decouple CARLA `--bridge-only` builds from the 40 GB UE4 workspace lock with safer shared-host memory defaults, guard destructive CARLA container replacement, reuse a single Chromium `Browser` across compatible tests in `media.browser.ts`, and replace hardcoded `20ms` sleeps in `fleet/bridge` tests (rejected: keeping `strictPort: true` and unconditional `--replace` that break or kill sibling sessions; cold-launching 7 separate SwiftShader Chromium processes in one test file).

Implementation guidance:
- **Overridable / ephemeral dev ports (`hang/app/vite.config.ts:41-43`, `sites/pub/vite.config.ts:19`, `sites/watch/vite.config.ts:19`, `hang/dev/`):**
  - In `hang/app/vite.config.ts`, honor `PORT` (defaulting to `1420`) with `strictPort: Boolean(process.env.PORT)`—falling back to a free port when `PORT` is unset for interactive multi-session dev, while failing fast if a caller/script explicitly requested a specific `PORT` so smoke harnesses never silently talk to another worktree's server.
  - Apply the same `PORT` + `strictPort: Boolean(process.env.PORT)` pattern in `sites/pub/vite.config.ts` (default `5174`) and `sites/watch/vite.config.ts` (default `5173`).
  - Coordinate with [`browser-tests-fresh-checkout.md`](/quest/m2/browser-tests-fresh-checkout.md) so `hang/dev/` dev and smoke workflows accept overridable relay/auth ports and temporary `RELAY_SECRET` keys rather than colliding on `127.0.0.1:4440` / `:4443` and shared in-tree `hang/dev/root.jwk`.
- **CARLA shared-host isolation (`carla/build/build.sh:38,62,90-120`, `carla/build/limits.sh:36-43`, `carla/sim/server.sh:21-30,171`):**
  - In `carla/build/build.sh`, make `--bridge-only` safe alongside a concurrent full UE4 build by isolating all three collision points: (1) a separate `--bridge-only` lock and Cargo target directory (`CARLA_BRIDGE_TARGET` or per-worktree isolation), (2) a distinct podman container name (e.g., including a per-invocation/target suffix so `podman run --replace` never kills a full build's `$container-bridge`), and (3) a private temporary output staging directory populated by snapshotting the existing stamped CARLA shipping artifacts from `$work/out` under a brief shared lock (or reading from an immutable stamped release dir) before copying the freshly built `libcarla_bridge.so` and building the runtime image—so `--bridge-only` can never hash or package a half-written `CarlaUE4-Linux-Shipping` binary.
  - In `carla/build/limits.sh`, support a configurable memory-fraction cap (e.g., `BUILD_MEMORY_FRACTION` or conservative default when running on a shared multi-agent host instead of grabbing up to 75% of total RAM / 36 GiB and 12/10 parallel C++ jobs) while preserving existing `BUILD_MEMORY`, `NINJA_JOBS`, and `UE_JOBS` overrides and keeping `limits.sh` tests green.
  - In `carla/sim/server.sh`, avoid silently killing another session's running `CARLA_NAME` container on accidental re-invocation: fail fast with an actionable error if a live container already owns `$name`, passing `--replace` only when opted in (e.g., `CARLA_REPLACE=1` or `--replace`, keeping systemd service units working as intended via their unit config or explicit flag) and update `carla/sim/server.test.sh` to cover both cases.
- **Reuse Chromium `Browser` in `hang/app/test/media.browser.ts` & remove sleeps in `fleet/bridge`:**
  - In `hang/app/test/media.browser.ts`, share a single headless Chromium `Browser` instance per distinct launch-flag profile (creating an isolated `BrowserContext` per test and closing contexts in `finally`) instead of cold-launching 7 separate SwiftShader Chromium processes in one test run—preserving distinct launches only where separate GPU processes are required.
  - Replace the 9 hardcoded `std::thread::sleep(Duration::from_millis(20))` calls (and the `2ms` poll sleep at line 186) in `fleet/bridge/src/socket.rs:186,498-621` with deterministic synchronization/readiness waiting (skip if [`shared-gpu-bridge.md`](/quest/m2/fleet/shared-gpu-bridge.md) has already retired `fleet/bridge/src/socket.rs`).
- **Validation:**
  - Run `just check-carla`, `just check-rs`, `just check-js`, and (where Chromium + `moq-relay` are available) `hang/app` `test:media` to confirm reduced wall-clock time and zero regressions.

## Related

- [Make browser smoke and media tests pass from a fresh nix develop checkout](/quest/m2/browser-tests-fresh-checkout.md) - touches `hang/dev/justfile` and local `hang` smoke orchestration
- [Unify CARLA and Fleet Vulkan bridges into one shared GPU bridge crate](/quest/m2/fleet/shared-gpu-bridge.md) - retires `fleet/bridge/src/socket.rs` and updates `carla/build/build.sh` bridge compilation
