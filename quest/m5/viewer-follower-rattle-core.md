# [M] Rewrite ViewerFollower scheduler core in native Rattle

## Goal

Extract and prove the sans-IO `ViewerFollower` admission, slot-transition, FIFO wait-queue, takeover, and finished-watch state machine from `shared/rs/src/viewer.rs` in native Rattle (`rattle/demos_follower`), and drive it from `shared/rs/src/viewer.rs` via transitional `mir2rs`—turning `shared/rs/tests/model.rs`'s state-machine checks into formal 64-bit Rattle proofs while shrinking `viewer.rs` to a thin `tokio::select!` + `moq_net::origin` shell.

## Plan

Implementation guidance:
- **Sans-IO `rattle/demos_follower` core (`rattle/demos_follower/`):**
  - Model `ViewerFollower`'s pure scheduling state in `#![never_panics]` native Rattle with explicit `u64` / `usize` path handles (or canonical path strings):
    - `Waiting` FIFO wait queue (arrival-order tickets, idempotent `push`, O(log N) `remove` and `pop`, no ticket wrap/collision).
    - Active `Slot` table bounded by `max_viewers: Option<usize>` with `Next::{Watch, Free, Wait, Read}` transitions on `Present`, `Absent`, `TaskEnded`, and `WatchChanged`.
    - Finished-watch table ensuring every aborted/superseded watch is cancelled when a path becomes absent or re-announced, preventing unbounded `finished` growth (preserving PR `#177`'s boundary fix).
    - Explicit action list emitted per step (`StartRead`, `CancelSlot(Departure)`, `StartWatch`, `AbortWatch`, `DrainAll`) so the async shell performs only I/O and task spawning.
  - Prove in 64-bit Rattle (zero new axioms, zero `unproved` modules):
    - Active slot count never exceeds `max_viewers` whenever `Some(max)` is configured.
    - A path is in at most one of `{active_slot, waiting_queue, finished_watch}` at any quiescent step (no duplicate readers or leaked watches).
    - FIFO admission order for queued paths and idempotent re-announcement while waiting.
    - Every active slot cancelled via `Present` emits `Departure::Replaced` and every slot cancelled via `Absent` or shutdown emits `Departure::Disconnected`, with at most one cancel signal per slot lifecycle.
- **Thin async shell in `shared/rs/src/viewer.rs`:**
  - Replace the hand-written `Waiting`, `Slot`, `Next`, and dispatch logic in `shared/rs/src/viewer.rs` with calls into `mir2rs`-generated `demos_follower`, keeping `Viewer`, `Departure`, `ViewerHandler`, and `ViewerFollower::run`'s public Rust API unchanged for `boy/rs`, `fleet/worker`, and `stage/godot/rs`.
  - Keep `shared/rs/tests/model.rs` and `shared/rs/tests/follower.rs` passing unchanged.

Verification when executing:
- Prove `rattle/demos_follower` cleanly (`snek prove --check`), refresh/upload MIR, and run `just ci`.

## Hosts

- linux - proves `rattle/demos_follower` and runs full `just ci`

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml`, `just check-rattle`, and `mir2rs` build wiring

## Related

- [Rewrite Fleet worker as a standalone native Rattle binary](/quest/m5/fleet-worker-native-rattle-bin.md) - consumes `rattle/demos_follower` directly in native Rattle without `mir2rs`
- [Rewrite MoQ Boy as a standalone native Rattle binary](/quest/m5/boy-native-rattle-bin.md) - consumes `rattle/demos_follower` directly in native Rattle without `mir2rs`
- [Rewrite Stage Godot producer as a standalone native Rattle binary](/quest/m5/stage-godot-native-rattle-bin.md) - consumes `rattle/demos_follower` directly in native Rattle without `mir2rs`
