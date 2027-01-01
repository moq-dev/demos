# [M] Rewrite Fleet worker as a standalone native Rattle binary

## Goal

Replace the remaining Rust Tokio/MoQ/IPC binary shell in `fleet/worker` (`main.rs`, `cli.rs`, `worker.rs`, `bridge.rs`, `sim.rs`, `video.rs`, `examples/fleet_probe.rs`, `tests/worker.rs`) with a standalone native Rattle binary (`rattle/fleet_worker`) built directly via `snek` (`mir2llvm` / verified x86-64) and packaged in `fleet/build/default.nix`, retiring `fleet/worker/Cargo.toml` and all `fleet/worker/**/*.rs` files.

## Plan

Implementation guidance:
- **Standalone native Rattle `rattle/fleet_worker` (`rattle/fleet_worker/`):**
  - Assemble the event loop over `rattle/fleet_core`, `rattle/gpu_bridge_core`, `rattle/demos_follower`, `rattle/demos_lease`, `rattle/demos_runtime` (`DemandGate` + shared CLI/env helper), and the native Rattle MoQ client/origin/broadcast/track/JSON/catalog runtime from [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201):
    - Connect to `sim.sock` (NDJSON poses + commands), `bridge.sock` (binary encoded H.264 + limits/configs/permit-release events), and `sensor.sock` (binary LiDAR frames) via Rattle's `std::os::unix::net::UnixStream` multiplexed with `epoll`/`timerfd`/`signalfd` (or `io_uring`)—preserving zero wakeups while parked (`!awake`, suspending the 250 ms heartbeat timer until `DemandGate` wakes).
    - Use `rattle/demos_runtime`'s shared CLI/env validation (including refusing unknown `MOQ_*` env vars while `fleet/run/stack.py` strips `MOQ_URL`).
    - Port `fleet_probe` (`fleet/worker/examples/fleet_probe.rs`) into a native Rattle probe binary (or subcommand) used by `just fleet acceptance` and `fleet/run/acceptance.py`.
- **Nix & workspace cutover (`fleet/build/default.nix`, `Cargo.toml`, `justfile`):**
  - Build `fleet-worker` and `fleet-probe` in `fleet/build/default.nix` from `rattle/fleet_worker` via `snek` instead of `rustPlatform.buildRustPackage`.
  - Delete `fleet/worker/` Rust sources and `Cargo.toml` (keeping `fleet/fixtures/`, `fleet/sim/`, `fleet/web/`, `fleet/run/`, `fleet/build/`), remove `"fleet/worker"` from root `Cargo.toml`, and update `shared/invariants/published.ts` and `justfile` (`check-rs`, `fuzz-wire`, `fleet-*`).
  - Port `fleet/worker/tests/worker.rs` end-to-end admission/idle/park/sensor tests to run directly against the native Rattle binary.

Verification when executing:
- Prove `rattle/fleet_worker` cleanly (`snek prove --check`), rebuild `.#fleet`, and run `just ci`, `just fuzz-wire`, `just fleet-headless`, `just fleet-smoke`, and `just fleet acceptance` on a Linux GPU host.

## Hosts

- linux - `fleet/worker` is Linux-only; proves and runs `rattle/fleet_worker` plus `just fleet-smoke` / `just fleet acceptance`

## Waiting

- kixel-ai/snek: [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for `UnixStream`, `epoll`/`timerfd`/`signalfd`) and [`kixel-ai/snek#869`](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` linking if QUIC/TLS links foreign C libraries) land and are pinned in `snek.toml`. Check: `gh issue view 930 --repo kixel-ai/snek --json state` and `gh issue view 869 --repo kixel-ai/snek --json state` both report `CLOSED`.
- moq-dev/moq: [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) (published native Rattle MoQ client/origin/broadcast/track/JSON/catalog runtime superseding Rust `moq-net`, `moq-tokio`, `moq-mux`, `moq-json`, `hang`, `kio`) lands and is consumable without Rust `moq-tokio`. Check: `gh issue view 15201 --repo moq-dev/moq --json state` reports `CLOSED`.

## Required

- [Rewrite Fleet worker admission, teleop, IPC, and sensor cores in native Rattle](/quest/m5/fleet-worker-rattle-core.md) - provides `rattle/fleet_core`
- [Rewrite ViewerFollower scheduler core in native Rattle](/quest/m5/viewer-follower-rattle-core.md) - provides `rattle/demos_follower`
- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - provides shared `DemandGate` and CLI/env validation

## Related

- [Rewrite gpu-bridge as a native Rattle staticlib for Godot](/quest/m5/gpu-bridge-native-rattle-staticlib.md) - unblocked once this quest drops `fleet/worker`'s Cargo dependency on `shared/gpu-bridge`
- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - final cleanup once all surviving native Rattle components have landed
