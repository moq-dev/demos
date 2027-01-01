# [S] Port shared DemandGate and CLI/env startup helpers to native Rattle

## Goal

Port the remaining shared runtime primitives from `shared/rs/src/{demand.rs,cli.rs}` into a shared native Rattle crate (`rattle/demos_runtime`)—providing one proved multi-track `DemandGate` (parking idle demos to zero CPU/timer wakeups until any watched track has demand, matching `shared/rs/tests/model.rs`'s demand model) and one shared CLI/env parser (flag/env precedence, unknown `MOQ_*` env refusal, redacted URL errors, and deprecated-flag rejection)—so Wave 2's native Rattle binaries (`fleet_worker`, `boy`, `stage_godot`) share one runtime foundation instead of hand-rolling per-demo idle loops or CLI parsing.

## Plan

Implementation guidance:
- **Shared `DemandGate` (`rattle/demos_runtime/src/demand.rt`):**
  - Build on `moq-dev/moq`'s native Rattle track-demand interface ([`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201)) so any number of watched output tracks park a producer until at least one track becomes wanted, draining stale transitions before arming and returning immediately if any track is already wanted.
  - Prove panic-freedom and the state invariants modeled in `shared/rs/tests/model.rs` (zero spurious wakeups while all tracks are unwanted; immediate return when reused across frames while wanted; clean error propagation if a watched track closes).
- **Shared CLI/env startup helper (`rattle/demos_runtime/src/cli.rt`):**
  - Port `shared/rs/src/cli.rs`'s shared argument/environment conventions across all native demo binaries: `--help`, shell completions, strict unknown-flag refusal, strict unknown-`MOQ_*`-env refusal (preserving `fleet/run/stack.py`'s stripped-`MOQ_URL` contract), redacted `--connect` URL error reporting (never echoing secret tokens), and deprecated-spelling checks.
  - Add unit tests matching `shared/rs/src/cli.rs` (`current_spellings_parse_and_pass`, `help_is_a_question`, `unknown_flags_fail`, `rejected_urls_are_redacted`, `released_spellings_are_refused`).

Verification when executing:
- Prove `rattle/demos_runtime` cleanly (`snek prove --check`) and run its native Rattle test suite plus `just ci`.

## Hosts

- linux - proves and tests `rattle/demos_runtime` natively on Linux

## Waiting

- kixel-ai/snek: [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for event/signal/socket multiplexing) lands and is pinned in `snek.toml`. Check: `gh issue view 930 --repo kixel-ai/snek --json state` reports `CLOSED`.
- moq-dev/moq: [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) (published native Rattle MoQ client/origin/broadcast/track/demand runtime) lands and is consumable without Rust `moq-tokio`. Check: `gh issue view 15201 --repo moq-dev/moq --json state` reports `CLOSED`.

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml` and `just check-rattle`

## Related

- [Rewrite Fleet worker as a standalone native Rattle binary](/quest/m5/fleet-worker-native-rattle-bin.md) - consumes `rattle/demos_runtime`
- [Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores](/quest/m5/boy-native-rattle-bin.md) - consumes `rattle/demos_runtime`
- [Rewrite Stage Godot producer as a standalone native Rattle binary](/quest/m5/stage-godot-native-rattle-bin.md) - consumes `rattle/demos_runtime`
- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - deletes `shared/rs/` once all native binaries consume `rattle/demos_runtime`
