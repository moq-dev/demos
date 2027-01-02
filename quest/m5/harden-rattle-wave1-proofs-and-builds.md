# [S] Harden Wave 1 Rattle proofs, enable MIR interpreter cross-checks, and contain generated Rust

## Goal

Close the proof gaps in `rattle/demos_lease` and `rattle/boy_core`, add `snek` MIR-interpreter cross-check coverage across all three Wave 1 Rattle crates (dropping `no-interp-reason`), and tighten local `mir2rs` hygiene (`.ignore`, clean emit directories, measured dev profile) before Wave 1 expands to `gpu_bridge_core` and `fleet_core`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` post-`#176` PR audit):
- ✅ Harden the existing Wave 1 crates now and sequence [`/quest/m5/gpu-bridge-rattle-core.md`](/quest/m5/gpu-bridge-rattle-core.md) (and transitively `fleet-worker-rattle-core.md`) after this quest rather than blocking Wave 1 on upstream `kixel-ai/snek` codegen deduplication—since `gpu_bridge_core` already sits behind CARLA/IPC/hot-path quests, upstream [`kixel-ai/snek#994`](https://github.com/kixel-ai/snek/issues/994) and [`kixel-ai/snek#998`](https://github.com/kixel-ai/snek/issues/998) track `rt.rs`/`simd.rs` and build-time `mir.rs` generation, and Wave 2 deletes the generated Rust (rejected: stalling Wave 1 indefinitely on `snek`; leaving `demos_lease`/`boy_core` proofs weak and `no-interp-reason` unexamined).
- ✅ Sequence this quest after [`/quest/m2/boy-media-status-and-web-hot-path.md`](/quest/m2/boy-media-status-and-web-hot-path.md) and [`/quest/m2/demos-follower-bounded-paths.md`](/quest/m2/demos-follower-bounded-paths.md) so `Crowd::apply` and `demos_follower` are modified and regenerated once rather than causing 30k-line `generated/mir.rs` merge conflicts.

Implementation guidance:
- **`rattle/demos_lease` (`rattle/demos_lease/{src/main.rt,specs/Lib.antt,proofs/Lib.antt,snek.toml}`, `shared/rs/src/lease.rs`):**
  - Replace 1-to-1 tautological specs with real behavioral theorems in `specs/Lib.antt` and `proofs/Lib.antt`: exclusivity (non-owner cannot modify/apply on an active lease), estop blocks motion and freezes `changed`, expiry clears estop and pilot, expiry is idempotent, and repeated idled commands never reclaim.
  - Delete the dead `demos_lease::release` export from `rattle/demos_lease/snek.toml:7` (`shared/rs/src/lease.rs:101-103` already delegates to `left`).
  - Unify `Time { us: u64, sub_us: u16 }` (`main.rt:8-12`, where `sub_us` is currently unconstrained) to `u128`/`u64` nanoseconds matching `boy_core`, and remove the redundant `parked.insert` + immediate `parked.remove` in `shared/rs/src/lease.rs:138-142`.
- **`rattle/boy_core` (`rattle/boy_core/{src/*.rt,specs/Lib.antt,proofs/*.antt,snek.toml}`):**
  - Enforce `1 <= controllers` (e.g. non-zero type or `ghost` invariant on `Crowd`) so `Crowd::tally` has no unconstrained `controllers == 0` corner.
  - Close real postcondition gaps: `Crowd::expire` (`anarchy.rt:106-119`, proving `players` unchanged, expired votes removed, live votes retained); `Crowd::apply` (`anarchy.rt:121-163`, proving `left` eviction, valid button update, 30 s cooldown enforcement, and `or_insert` non-extension); `Crowd::frame` (`anarchy.rt:181-185`, propagating `cancelled`); `Queue::record` (`input.rt:190-202`, active coalescing); `input::echo` (`input.rt:30-39`, completeness); and `status::breakdown` (`status.rt:50-81`, label ordering and `Input` latency).
  - Replace `stats::secs`'s `Duration::from_nanos` → `f64` → `MaybeNan` → `.round()` → `FloatCast` round-trip (`stats.rt:24-28`) with exact integer rounding `(ns as u128 + 500_000_000) / 1_000_000_000` (shrinking `mir.rs` by dropping float/Duration lowering).
  - Remove test-only `Batch::pop_first` export (`rattle/boy_core/snek.toml:14`) if callers can inspect via the public API cleanly.
- **MIR interpreter cross-checks (`rattle/{demos_lease,demos_follower,boy_core}/snek.toml`):**
  - Add `snek` `calls` scripts or `interpreted` case functions exercising exported transitions (including `BTreeMap` insertions/removals/drops) across all three crates and drop `no-interp-reason`, closing the verification gap on ~50k LOC of `unsafe` `rt::must`/`assert_unchecked` generated Rust ([`kixel-ai/snek#995`](https://github.com/kixel-ai/snek/issues/995)).
- **Local `mir2rs` hygiene (`justfile`, `.ignore`, `Cargo.toml`):**
  - Clean target directories before `snek rs emit` in `just check-rattle` and `just prove` (`justfile:166-179`) so stale generated files never linger across `mir2rs` upgrades.
  - Add `.ignore` excluding `rattle/*/generated/` so `rg`, editors, and agents aren't drowned in 64k LOC of generated Rust.
  - Measure dev build + test turnaround with `[profile.dev.package.{demos_lease,demos_follower,boy_core}]` (`debug = false`, `opt-level = 0` vs `1` vs `2`); keep only if it improves measured wall-clock turnaround (do not slow down compiling the 30k-line `boy_core` module without a real win).

Verification when executing:
- Run `just prove`, `snek upload --check`, `just ci`, and `just boy-smoke`.

## Required

- [Eliminate MoQ Boy status/media copy overhead and web churn](/quest/m2/boy-media-status-and-web-hot-path.md) - modifies `rattle/boy_core/src/anarchy.rt` (`Crowd::apply`) and regenerates `rattle/boy_core/generated/` first
- [Prove bounded waiting paths in rattle/demos_follower with overflow recovery](/quest/m2/demos-follower-bounded-paths.md) - modifies and regenerates `rattle/demos_follower/` first

## Related

- [Eliminate redundant Nix evals, split check/smoke CI caches, and serial npm view spawns](/quest/m2/ci-workflows-and-release-speed.md) - caches the 450 MB `snek` toolchain and narrows `rattle/` Nix filesets and CI triggers
- [Rewrite gpu-bridge protocol, capacity, and slot-lifecycle cores in native Rattle](/quest/m5/gpu-bridge-rattle-core.md) - sequenced after this quest so remaining Wave 1 crates inherit the strengthened proof and interpreter bar
