# [S] Harden World controls, latency caches, shared Rust CLI helpers, and cross-language proofs

## Goal

Fix touch drag, window-blur stuck keys, and stale restart latency caches in `world/web`, deduplicate the shared Rust CLI arg helpers into `shared/rs`, and add cross-language golden vectors and boundary tests for `world/`. (Standalone `pointcloud/` hardening is dropped because `pointcloud/` is retiring into Fleet LiDAR via `/quest/m2/retire-pointcloud.md`.)

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt; updated 2026-12-31 after maintainer Fleet multi-sensor plan):
- ✅ Extract the verbatim-duplicated `Config::parse_args` / `Config::check_deprecated` helpers across `world/rs`, `boy/rs`, `fleet/worker`, and `stage/godot/rs` (and `pointcloud/rs` if still present when this lands) into `shared/rs` rather than keeping identical copies (rejected: maintaining duplicate copies of deprecated-arg handling).
- ✅ Drop standalone `pointcloud/` hardening here rather than investing in a demo slated for retirement once Fleet LiDAR ships (`/quest/m2/retire-pointcloud.md`).

Implementation guidance:
- **`world/web` fixes (`world/web/src/{view,world,latency}.ts`):**
  - Track pointer drag deltas from previous `clientX`/`clientY` in `world/web/src/view.ts:76-92` instead of `event.movementX`/`event.movementY` (which is `0` for touch pointers on Safari/WebKit).
  - Verify in a real browser whether Alt-Tabbing with `W` held leaves keys stuck (since browsers fire `blur` on the focused canvas, `view.ts:79` may already release keys unless focus was outside the canvas); add a `window` `"blur"` listener and test only if reproducible.
  - Clear `this.#arrived`, `this.#decoded`, and `Latency` (`#paints`/`#timings`/`#pending`) in `world/web/src/world.ts:121-145` and `latency.ts:59-80` whenever the broadcast restarts or the `broadcast` attribute switches, preventing timestamp collisions with the previous broadcast's PTS.
- **Shared Rust CLI dedupe (`shared/rs`, `{world,boy}/rs/src/main.rs`, `fleet/worker/src/cli.rs:40-56`, `stage/godot/rs/src/main.rs:40-56`):**
  - Move `Config::parse_args` and `Config::check_deprecated` into `shared/rs` and call them from `world/rs`, `boy/rs`, `fleet/worker`, and `stage/godot/rs` (plus `pointcloud/rs` if it has not yet been retired).
- **Mechanical proofs:**
  - `world/`: add shared cross-language golden vectors covering `Control` (`world/web` → `world/rs`), `TimingSnapshot` (`world/rs` → `world/web`), and the pixel marker (`world/rs` `mark_frame` → `world/web` `readMarker`); add `proptest` coverage for `world/rs/src/{input,scene}.rs`; add direct tests for `World` (`world.ts`) broadcast restart/switch cache clearing and `frame-timing` fallback, plus `view.ts` touch drag and `window` blur.

Verification when executing:
- Run `just ci` and `just world-smoke`.

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared `shared/rs` crate
- [Retire standalone pointcloud/ demo after Fleet LiDAR ships](/quest/m2/retire-pointcloud.md) - supersedes standalone `pointcloud/` hardening
