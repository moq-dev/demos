# [M] Rewrite Stage Godot producer as a standalone native Rattle binary

## Goal

Replace the remaining Rust Tokio/MoQ/TCP binary shell in `stage/godot/rs` (`main.rs`, `examples/stage_probe.rs`, `examples/stage_wire_peer.rs`) with a standalone native Rattle binary (`rattle/stage_godot`) built directly via `snek`, retiring `stage/godot/rs/` completely (or drop this quest outright if `stage/` is retired from `moq-dev/demos` before its waits clear).

## Plan

Implementation guidance:
- **Standalone native Rattle `rattle/stage_godot` (`rattle/stage_godot/`):**
  - Build on `rattle/stage_core`, `rattle/demos_follower`, `rattle/demos_lease`, `rattle/demos_runtime` (`DemandGate` + shared CLI/env helper), `snek`'s proved `rattle/sha256` (replacing the Rust `sha2` crate for content-addressed `assets/{digest}` track names), and the native Rattle MoQ client/origin/broadcast/track/JSON runtime from [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201):
    - Accept Godot's local TCP ingest connection (`127.0.0.1:4777`) via Rattle's `std::net::TcpListener`/`TcpStream`, enforcing `MAX_MESSAGE`/`MAX_FRAME`/`MAX_ASSET` bounds and parking cleanly on `DemandGate` with zero idle wakeups.
    - Replace `examples/stage_wire_peer.rs` and `examples/stage_probe.rs` with native Rattle binaries (or subcommands) so `just stage-differential` and `just stage-godot` continue to verify cross-language wire parity against `stage/web` and `stage/mujoco`.
- **Workspace cleanup:**
  - Delete `stage/godot/rs/`, remove `"stage/godot/rs"` from root `Cargo.toml`, and update `justfile` (`stage-differential`, `fuzz-wire`, `stage-godot`), `shared/invariants/published.ts`, and `stage/README.md`.
  - If `stage/` has been retired from `moq-dev/demos` (local-R&D hold ended in retirement) before this quest unblocks, close/delete this quest instead of implementing it.

Verification when executing:
- Prove `rattle/stage_godot` cleanly (`snek prove --check`), build the native binary via `snek`, and run `just ci`, `just fuzz-wire` (`just stage-differential`), and `just stage-godot`.

## Hosts

- linux - proves and builds native `rattle/stage_godot` and runs `just ci` + `just stage-godot`

## Waiting

- kixel-ai/snek: [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for `TcpListener`/`TcpStream`, `epoll`/`signalfd`) and [`kixel-ai/snek#869`](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` linking if QUIC/TLS links foreign C libraries) land and are pinned in `snek.toml`. Check: `gh issue view 930 --repo kixel-ai/snek --json state` and `gh issue view 869 --repo kixel-ai/snek --json state` both report `CLOSED`.
- moq-dev/moq: [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) (published native Rattle MoQ client/origin/broadcast/track/JSON runtime) lands and is consumable without Rust `moq-tokio`. Check: `gh issue view 15201 --repo moq-dev/moq --json state` reports `CLOSED`.

## Required

- [Rewrite Stage wire codec, scene validator, and teleop core in native Rattle](/quest/m5/stage-wire-and-teleop-rattle-core.md) - provides `rattle/stage_core`
- [Rewrite ViewerFollower scheduler core in native Rattle](/quest/m5/viewer-follower-rattle-core.md) - provides `rattle/demos_follower`
- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - provides shared `DemandGate` and CLI/env validation

## Related

- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - final cleanup once all surviving native Rattle components have landed
