# [S] Harden World and Pointcloud controls, bounds, and cross-language proofs

## Goal

Fix touch drag, window-blur stuck keys, and stale restart latency caches in `world/web`, bound hostile manifests, stalled coarse-tile queues, zero-height `NaN` camera math, and compact wheel hijack in `pointcloud/web`, deduplicate the shared Rust CLI arg helpers into `shared/rs`, and add cross-language golden vectors and boundary tests for both demos.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Extract the verbatim-duplicated `Config::parse_args` / `Config::check_deprecated` helpers across `pointcloud/rs`, `world/rs`, and `boy/rs` into `shared/rs` rather than keeping three identical copies (rejected: maintaining three copies of deprecated-arg handling).
- ✅ Enforce explicit schema bounds on `pointcloud/web`'s `manifestSchema` matching `pointcloud/rs` (`MAX_POINTS = 1 << 20`, bounded `tiles.length`, finite non-overflowing bounding-box spans, positive `targetHz` floor) and cap `pull.pending` concurrency on coarse tiles (rejected: relying on `#lod` demotion, which never runs for coarse tiles).

Implementation guidance:
- **`world/web` fixes (`world/web/src/{view,world,latency}.ts`):**
  - Track pointer drag deltas from previous `clientX`/`clientY` in `world/web/src/view.ts:76-92` instead of `event.movementX`/`event.movementY` (which is `0` for touch pointers on Safari/WebKit).
  - Verify in a real browser whether Alt-Tabbing with `W` held leaves keys stuck (since browsers fire `blur` on the focused canvas, `view.ts:79` may already release keys unless focus was outside the canvas); add a `window` `"blur"` listener (matching `pointcloud/web/src/controls.ts:68-69`) and test only if reproducible.
  - Clear `this.#arrived`, `this.#decoded`, and `Latency` (`#paints`/`#timings`/`#pending`) in `world/web/src/world.ts:121-145` and `latency.ts:59-80` whenever the broadcast restarts or the `broadcast` attribute switches, preventing timestamp collisions with the previous broadcast's PTS.
- **`pointcloud/web` fixes (`pointcloud/web/src/{tiles,wire,controls}.ts`):**
  - Cap in-flight `pull.pending` size/concurrency in `tiles.ts:138-175` (closing oldest unfinished groups when exceeding the cap) so a stalled or hostile coarse tile cannot leak memory/promises unboundedly.
  - Bound `manifestSchema` (`wire.ts:5-27`): cap `tiles.length` and `maxPoints` (`<= 1 << 20`), validate finite `max[i] - min[i]` spans, and enforce a sensible `targetHz` floor so `3000 / targetHz` cannot overflow to `Infinity`.
  - Guard `controls.ts:24-25` against `canvas.clientHeight === 0` (`NaN` camera poison), and only call `event.preventDefault()` on `wheel` (`controls.ts:40-48`) in `compact` mode when the embed is focused/active so scrolling past a compact embed does not hijack host page scrolling.
- **Shared Rust CLI dedupe (`shared/rs`, `{pointcloud,world,boy}/rs/src/main.rs`):**
  - Move `Config::parse_args` and `Config::check_deprecated` into `shared/rs` and call them from `pointcloud/rs`, `world/rs`, and `boy/rs`.
- **Mechanical proofs:**
  - `world/`: add shared cross-language golden vectors covering `Control` (`world/web` → `world/rs`), `TimingSnapshot` (`world/rs` → `world/web`), and the pixel marker (`world/rs` `mark_frame` → `world/web` `readMarker`); add `proptest` coverage for `world/rs/src/{input,scene}.rs`; add direct tests for `World` (`world.ts`) broadcast restart/switch cache clearing and `frame-timing` fallback, plus `view.ts` touch drag and `window` blur.
  - `pointcloud/`: add a cross-language golden `Manifest` vector between `pointcloud/rs` and `pointcloud/web`; add fuzz/boundary tests for hostile manifests in `wire.ts`, stalled coarse tiles in `tiles.test.ts`, `controls.ts` zero-height/wheel behavior, and `view.ts` `webglcontextlost`/`webglcontextrestored`.

Verification when executing:
- Run `just ci`, `just world-smoke`, and `just pointcloud-smoke`.

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared `shared/rs` crate
