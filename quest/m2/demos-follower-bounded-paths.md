# [S] Prove bounded waiting paths in rattle/demos_follower with overflow recovery

## Goal

Enforce and prove a strict upper bound on waiting/tracked announcement paths in `rattle/demos_follower` and `shared/rs/src/viewer.rs` so hostile or runaway announcement floods cannot allocate unbounded maps, slabs, or `FuturesUnordered` watches—while recovering and admitting still-live announcements once capacity frees up so legitimate viewers announced during a flood are never permanently starved.

## Plan

Physical budget & baseline:
- **Unbounded waiting state (`shared/rs/src/viewer.rs:58-127`, `rattle/demos_follower/src/main.rt:144-160, 232-243`):** `ViewerFollower::max_viewers` bounds only `scheduler.active` (running tasks). Every accepted `Announcement::Present` inserts unconditionally into `ids: HashMap<Path, usize>`, `bindings: Slab<Binding>`, `scheduler.paths: BTreeMap<usize, Place>`, `scheduler.order: BTreeMap<u64, usize>`, and `watches: FuturesUnordered<_>`. Under a flood of `100k` announcements, memory and watch polling grow without bound even when `max_viewers: Some(64)`.
- **Target:** Proved Rattle MIR invariant `length paths <= max_paths` (and bounded `order` / `watches`) with `O(1)` rejection of excess announcements before inserting into `ids`/`bindings`, plus guaranteed post-flood recovery so legitimate viewers still announced on the origin are admitted once slots free up. Keep `changed()`'s existing `moq_net::Following::available()` refusal-wait behavior (`shared/rs/src/viewer.rs:183`) intact.

Implementation guidance:
- Add `max_paths: usize` (or `max_waiting`) to `rattle/demos_follower::Scheduler` and prove in 64-bit Rattle MIR that `paths` and `order` never exceed `max_paths` across arbitrary sequences of `present`, `absent`, `finished`, and `rebind` events, tracking an `overflowed: bool` flag whenever an excess announcement is rejected so `shared/rs/src/viewer.rs` never inserts excess paths into `ids`, `bindings`, or `watches`.
- Also clean up two boundary issues while regenerating `rattle/demos_follower`:
  - Fix the `WatchChanged(true)` at `u64::MAX` spec wart (`rattle/demos_follower/src/main.rt:62-75, 130-137`, `specs/Lib.antt:150-156`) by transitioning `Finished -> None` before returning `DrainAll` (dropping the `removed Action.DrainAll _ _ = 0` special case so `shared/rs/src/viewer.rs:112-117, 163` does not rely on statement ordering to avoid a dead `AbortHandle` panic).
  - In `shared/rs/src/viewer.rs`: route `binding.start()` errors (`viewer.rs:106, 121`) and `JoinError` (`viewer.rs:74`) through the shutdown `core::drain` + `tasks.join_next().await` cleanup path (or narrow `ViewerHandler::left`'s doc contract explicitly if callers also drop `run()`), and skip the temporary `Binding` insert+remove on `Absent` for untracked paths (`viewer.rs:94-97`).
- Implement overflow recovery in `shared/rs/src/viewer.rs`: when a tracked path leaves and `overflowed` is set, re-list the origin's live announcements (e.g. via a fresh `origin.announced()` scan or listing pass) to admit waiting live viewers without losing edge-triggered announcements that arrived while full.
- Re-prove with `snek prove --write`, refresh/upload MIR (`snek upload --check`), regenerate `mir2rs` outputs, and update `shared/rs/src/viewer.rs` + its model/property tests—including a **flood-then-recover test** verifying (1) map/watch cardinality never exceeds `max_paths` during a flood and (2) a legitimate viewer announced while full is admitted once flood paths withdraw.

Verification when executing:
- Run `just check-rattle`, `snek upload --check`, `just ci`, and `just fuzz-wire`.

## Related

- [Eliminate MoQ Boy status/media copy overhead and web churn](/quest/m2/boy-media-status-and-web-hot-path.md) - consumer of `ViewerFollower` for crowd-controlled games
- [Harden Wave 1 Rattle proofs, enable MIR interpreter cross-checks, and contain generated Rust](/quest/m5/harden-rattle-wave1-proofs-and-builds.md) - sequenced after this quest to add MIR interpreter coverage without `mir.rs` merge conflicts
- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - consumes `rattle/demos_follower` in Wave 2
