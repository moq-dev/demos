# [S] Prove bounded waiting paths in rattle/demos_follower

## Goal

Enforce and prove a strict upper bound on waiting/tracked announcement paths in `rattle/demos_follower` and `shared/rs/src/viewer.rs` so hostile or runaway announcement floods cannot allocate unbounded maps, slabs, or `FuturesUnordered` watches, and make `ViewerFollower`'s `changed()` loop fail closed instead of busy-spinning on persistent non-`Closed` errors.

## Plan

Physical budget & baseline:
- **Unbounded waiting state (`shared/rs/src/viewer.rs:58-127`, `rattle/demos_follower/src/main.rt:144-160, 232-243`):** `ViewerFollower::max_viewers` bounds only `scheduler.active` (running tasks). Every accepted `Announcement::Present` inserts unconditionally into `ids: HashMap<Path, usize>`, `bindings: Slab<Binding>`, `scheduler.paths: BTreeMap<usize, Place>`, `scheduler.order: BTreeMap<u64, usize>`, and `watches: FuturesUnordered<_>`. Under a flood of `100k` announcements, memory and watch polling grow without bound even when `max_viewers: Some(64)`.
- **Unbounded spin risk (`shared/rs/src/viewer.rs:170-180`):** `changed()` loops on `Ok(None) | Err(_) => {}`, relying entirely on `moq_net::Following::available()` never returning an immediate persistent non-`Closed` error (otherwise 100% CPU busy-spin).
- **Target:** Proved Rattle MIR invariant `length paths <= max_paths` (and bounded `order` / `watches`) with `O(1)` fail-closed rejection of excess announcements before inserting into `ids`/`bindings`, and fail-closed error propagation/termination on non-`Closed` `available()` errors.

Implementation guidance:
- Add `max_paths: usize` (or `max_waiting`) to `rattle/demos_follower::Scheduler` and prove in 64-bit Rattle MIR that `paths` and `order` never exceed `max_paths` across arbitrary sequences of `present`, `absent`, `finished`, and `rebind` events, returning an explicit reject/forget outcome for excess announcements so `shared/rs/src/viewer.rs` never inserts them into `ids`, `bindings`, or `watches`.
- Audit `shared/rs/src/viewer.rs:170-180` (`changed()`): handle `Err(err)` fail-closed (or log and break/propagate rather than spinning tight).
- Re-prove with `snek prove --write`, refresh/upload MIR (`snek upload --check`), regenerate `mir2rs` outputs, and update `shared/rs/src/viewer.rs` + its model/property tests (including an announcement-flood test asserting map/watch cardinality never exceeds `max_paths`).

Verification when executing:
- Run `just check-rattle`, `snek upload --check`, `just ci`, and `just fuzz-wire`.

## Related

- [Eliminate MoQ Boy status/media copy overhead and web churn](/quest/m2/boy-media-status-and-web-hot-path.md) - sets `max_viewers: Some(...)` for `moq-boy`
- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - consumes `rattle/demos_follower` in Wave 2
