# [S] Eliminate Fleet Web WebGL2 VBO thrash, Canvas2D projection blowup, and layout reflows

## Goal

Eliminate browser main-thread and GPU waste in `fleet/web` (`@moq/demo-fleet`): replace per-draw WebGL2 VBO reallocations and uncached uniform lookups with a persistent 4-VBO ring, batch Canvas2D LiDAR projection/yard sweeps from 1,536 draw calls down to 3, move 60–120 Hz yard markers onto compositor-only `transform: translate3d`, and fast-path immutable roster validation in `viewerStatus`.

## Plan

Physical budget & baseline:
- **WebGL2 LiDAR (`fleet/web/src/lidar.ts:79, 91-120, 171-191`):** Calls `gl.getUniformLocation()` `22×` per draw; calls `gl.bufferData(..., DYNAMIC_DRAW)` `4×` on the same VBO per draw (`61.4 KB` re-uploaded every draw even when 3 of 4 scans are unchanged on `push()` and 0 of 4 changed on orbit/zoom); calls `#draw()` synchronously inside `pointermove`/`wheel` (120–240 full WebGL draws/s on high-rate mice/trackpads); enables 4× MSAA (`antialias: true`) on a context drawing both `discard`-clipped points and line art (range rings, chassis outline, heading arrow at `lidar.ts:102, 116-118`). Target: **0 `getUniformLocation` calls per draw**, **1 `bufferSubData` on `push()` / 0 uploads on orbit/zoom**, **≤1 draw per vsync** (`0 Hz` idle), and `antialias: false` only if a before/after 1×-DPR visual check confirms line art does not visibly alias (otherwise keep `antialias: true`).
- **Canvas2D LiDAR projection & yard sweep (`fleet/web/src/scan.ts:13-68`, `draw.ts:36-42, 87-108`, `map.ts:146-156`):** Allocates up to `1,536` `{ left, top }` objects per scan (`23,040`/s) and runs up to `1,536` `fillStyle` + `fillRect()` calls on the `1280×720` projection canvas AND another `1,536` on the `1008×720` yard canvas (`38,400` `fillRect`/s across 15 Hz scan + 10 Hz overlay updates); tears down and re-subscribes the nested `frame.run(rgb)` effect `15×/s` (`draw.ts:87-94`); tears down/recreates expiry timers `25×/s` (`fleet.ts:116-121`). Target: **3 batched `beginPath`/`rect`/`fill` passes** per canvas (500× fewer Canvas2D ops), **0 per-point `{ left, top }` allocations**, flat reactive effect, decoupled 15 Hz scan vs 10 Hz overlay redraws.
- **Yard markers & 30 Hz status churn (`fleet/web/src/map.ts:104-111, 186-200`, `style.css:358-370`, `fleet.ts:21-33`, `views.ts:297`):** Mutates layout-triggering `style.left`/`style.top` on all 16 markers at `60–120 Hz` (`960–1,920` layout mutations/s); re-runs `Moq.Path.from()` `57×/tick` (`1,710`/s) + `17` `Set` allocations in `viewerStatus` to re-validate immutable agent/camera/sensor names; replaces drone altitude `<svg>` via `replaceChildren(icon("altitude"), value)` on every 0.1 m change. Target: **0 forced layout invalidations/s** on marker movement (`transform: translate3d`), fast-path roster validation when structure is unchanged, in-place altitude text node.

Implementation guidance:
- In `lidar.ts`: cache all `WebGLUniformLocation`s once at `renderer(gl)` init; allocate a 4-slot persistent VBO ring (or single `4 × MAX_SCAN` VBO updated via `bufferSubData` on `push()`); coalesce `pointermove`/`wheel` redraws behind a dirty flag + on-demand `requestAnimationFrame` (keeping `0 Hz` idle); disable `antialias: true` only after a 1×-DPR visual check of the range rings, chassis outline, and heading arrow (`lidar.ts:102, 116-118`) confirms no jagged crawling edges.
- In `scan.ts`, `draw.ts`, and `map.ts`: inline projection math without `{ left, top }` allocations; batch points by the 3 surface classes (`0..2`) using `ctx.beginPath()` + `ctx.rect(...)` + `ctx.fill()`; flatten `draw.ts:87-108`'s nested `frame.run` effect; decouple yard LiDAR sweep redraws from 10 Hz overlay updates; replace 25 Hz scan/overlay expiry timer teardown in `fleet.ts:116-121` with timestamp checks.
- In `map.ts` / `style.css`: anchor `.marker` at `left: 0; top: 0` and animate via `transform: translate3d(...) translate(-50%, -50%)` using `ResizeObserver`-cached yard dimensions (or container units) so marker updates stay compositor-only.
- In `fleet.ts` / `views.ts`: fast-path `viewerStatus` validation against the previous validated roster shape so `Moq.Path.from()` only runs on roster change; update drone altitude via a persistent `Text` node.
- **Measurement & hillclimb gate:** Measure before/after Chromium main-thread frame time, forced layout count, and JS allocation rate during active LiDAR orbit + 16-agent patrol + projection overlay. Keep only measured gains; revert any change without a measurable improvement.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just fleet-layout-smoke`, and (on a Linux GPU host) `just fleet-smoke` + `just fleet acceptance`.

## Required

- [Fix Fleet touch assist, LiDAR blind-driving, WebGL lifecycle, and sensor boundaries](/quest/m2/fleet-fix-touch-driving-and-sensor-boundaries.md) - lands correctness fixes on `fleet/web/src/{lidar,fleet,map,views}.ts` before hot-path rewrites

## Related

- [Replace Fleet GDScript LiDAR raycasting crutch with a C++ raycaster](/quest/m2/fleet-cpp-lidar-raycaster.md) - producer-side LiDAR hot path
