# [S] Fix Fleet touch assist, LiDAR blind-driving, WebGL lifecycle, and sensor boundaries

## Goal

Fix Fleet's remaining interaction, driving-safety, WebGL lifecycle, and sensor-boundary bugs surfaced after PRs `#174`, `#186`, `#188`, `#196`, `#198`, and `#199`—restoring the 44 px nearest-marker touch assist on iOS Safari, closing the residual LiDAR-hover blind-driving hole and stale hints, fixing `FleetControl`'s unplugged-pad `#centered` safety regression and idle gamepad polling, keeping one persistent WebGL2 `Cloud` across agent switches, hardening overlay bounds/metrics, and removing brittle `sensors[0]` assumptions.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` post-`#176` PR audit):
- ✅ Preserve `#196`'s intentional hover-while-driving behavior for RGB camera vehicles, and narrow the fix specifically to the residual LiDAR-focused case where focusing a dual-sensor agent (`car-01`) in LiDAR mode (`#selected === agent.id`) and hovering another RGB vehicle unsubscribes `car-01`'s LiDAR track while `unseen()` falls through to `video(car-01) === "unavailable"` (`false`) and leaves `canDrive() === true` (rejected: disabling hover-while-driving for RGB camera vehicles).
- ✅ Sequence [`/quest/m2/fleet-web-render-and-layout-hot-path.md`](/quest/m2/fleet-web-render-and-layout-hot-path.md) after this correctness quest because both heavily edit `fleet/web/src/{lidar,fleet,map,views}.ts` (rejected: racing correctness and hot-path rewrites on the same files).

Implementation guidance:
- **Touch & driving safety (`fleet/web/src/{roster,views,controls}.ts`, `fleet/web/layout.ts`):**
  - `roster.ts:94-119`: detect touch via `pointerdown` (`pointerType === "touch"`) or `touchstart` instead of `click`'s `event.pointerType` (which is `undefined` on Safari/WebKit plain `MouseEvent` clicks, disabling the 44 px nearest-marker assist on iOS), register via `effect.event(...)`, and add a Safari-style plain-`MouseEvent` test in `fleet/web/layout.ts`.
  - `views.ts:75-85, 261, 295`: treat a focused agent as `unseen` whenever `#selected === agent.id || !agent.cameras.length` and `track.ready !== agent.id` (even while another RGB vehicle is hovered and `controller.lidar` is temporarily `undefined`), and suppress keyboard driving hints whenever `!canDrive()` / LiDAR is loading or unavailable.
  - `controls.ts:127, 189-203` & `views.ts:325-329`: prune disconnected pad indices from `FleetControl.#centered` against the actual list of connected pads (`connectedGamepads()`) while passing the `canDrive` boolean separately (never pruning `#centered` merely because `views.ts` passed `[]` during a brief LiDAR stall or while `!canDrive()`), with an unplug→replug-deflected-pad regression test in `fleet/web/src/controls.test.ts`; gate `pollGamepads` on active driving capability (`control && canDrive`) so spectating/offline/no-video views never spin a 60 Hz gamepad rAF loop.
- **WebGL2 `Cloud` lifecycle, projection/overlay accounting, and browser compat (`fleet/web/src/{lidar,layers,fleet,views,map}.ts`):**
  - `lidar.ts:141, 152, 159-162`: guard `input.setPointerCapture(e.pointerId)` and `renderer(gl)` (constructor + `webglcontextrestored`) in `try/catch`, reporting shader/context init errors through `report(...)`.
  - `layers.ts:75-107, 121-155`: keep one persistent `Cloud` WebGL2 renderer across agent switches (clearing `#history` on agent change instead of tearing down and recompiling shaders on every switch), and gate the 1 Hz `meter()` intervals only when the chips are hidden inside a closed narrow popover (`< 1250 px`, `aria-expanded="false"`) **and** the network HUD is closed (keeping meters active whenever desktop chips `>= 1250 px` are visible or the HUD reads `track.bitrate()`).
  - `fleet.ts:191-204, 294-309` & `views.ts:132-137, 154, 166-175`: unsubscribe `projection` when RGB `video_state === "unavailable"`; increment `#bytes[name]` only after `decodeScan`/`decodeOverlay` validation; bound decompressed `overlay` size safely (if `@moq/net`'s `frame.readAll()` lacks a decompressed-byte limit for `Compression::Deflate`, file a grounded upstream `moq-dev/moq` issue with the exact API gap); clear stale RGB `videoLatency()` when returning from LiDAR until a fresh frame paints; report projection LiDAR and Path/Radar (`overlay`) bitrates in `NetworkStatsHud`; add `title` tooltips to Previous/Next agent buttons.
  - `map.ts:40`: replace ES2025 `Uint8Array.fromBase64(...)` with standard `atob` decoding so the aerial WebP canvas works on all browsers with `createImageBitmap`.
- **Worker & probe/smoke/gallery boundaries (`fleet/worker/src/worker.rs`, `fleet/worker/examples/fleet_probe.rs`, `fleet/web/smoke.ts`, `gallery/src/demos.ts`):**
  - `fleet/worker/src/worker.rs:89-97`: verify re-serialized overlay JSON stays `<= 4096` bytes after rewriting `frame.timestamp_us` (drop + log rather than emitting an oversized frame that viewers reject).
  - `fleet/worker/examples/fleet_probe.rs:250-264, 313` & `fleet/web/smoke.ts:154, 162, 182`: replace hardcoded `sensors[0]`-is-`"lidar"` assumptions with explicit `.find(|s| s.id == "lidar")` lookups (drones advertise `"overlay"` at index 0).
  - `gallery/src/demos.ts:44-63`: update Fleet's `controls` and `facts` copy to highlight 3D LiDAR orbit, LiDAR-on-RGB projection, and Path/Radar overlays.
  - *(Note: `fleet/worker/src/sensors.rs:25-30` currently constructs `catalog::Producer` for camera-free robots solely because published `moq-mux` `0.22.9` has no standalone public `Timebase` constructor—do not add a local shim; file upstream in `moq-dev/moq` if worth eliminating the empty `sensors` catalog track later.)*

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just fleet-layout-smoke`, and (on a Linux GPU host) `just fleet-smoke`.

## Related

- [Eliminate Fleet Web WebGL2 VBO thrash, Canvas2D projection blowup, and layout reflows](/quest/m2/fleet-web-render-and-layout-hot-path.md) - sequenced after this quest on the same `fleet/web/src/` files
- [Replace Fleet GDScript LiDAR raycasting crutch with a C++ raycaster](/quest/m2/fleet-cpp-lidar-raycaster.md) - tracks simulator-side proximity radar vertical clearance and `yard_layout.json` bounds derivation
