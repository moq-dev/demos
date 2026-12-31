# [M] Harden Hang peer boundaries, canvas layout, audio meter, and WebGL compositing

## Goal

Fix the untrusted-peer DoS/prototype-key/remote-zoom bugs, zero-viewport `NaN` cascades, `300×150` canvas init skip, `Space.area` DPR drift, `#rip` depth-write clipping, departing-tile clamping, unnormalized RMS audio volume, `passDrags` blur stickiness, and local-identity ghost tile in `hang/app/src/`, and cover each boundary with deterministic unit/DOM/WebGL tests.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Keep spatial audio panning wiring (`WatchBroadcast.#pan` → `member.audio.pan`) in `/quest/m2/hang/drop-room-watch-shims.md` (already gated on `@moq/watch`/`@moq/room` `0.23.0`, which ships `pan` on `moq-dev/moq` `main`) rather than adding a throwaway `StereoPannerNode` shim now (rejected: duplicating gain/fade/panner glue in Hang right before `0.23.0`).
- ✅ Drive `Chat`, `Status`, and `Volume` overlay clearances from `room.space.area` and consolidate `passDrags` + coarse-pointer listeners into one shared utility rather than maintaining three diverging hardcoded pixel constants and two pointer-passthrough copies (rejected: patching `passDrags` and `sup.tsx` in isolation while leaving the duplicated magic numbers).

Implementation guidance:
- **Untrusted peer & metadata boundaries (`hang/app/src/room/{video,space,layout,peers,metadata,gesture}.ts`):**
  - Clamp/sanitize remote `video.display` dimensions in `Video.#runTargetSize` (`video.ts:144-150`) and `Video.#runRenderSize` (`video.ts:174-182`): ignore non-finite or `<= 0` dimensions, bound per-tile display area contribution to `Space.#runScale` (`space.ts:606-625`) so a peer advertising `1e6×1e6` cannot shrink everyone else to `<1px`, guard `canvasArea === 0` and `size.y === 0` in `Space.#arrange` / `layout.ts:22-26`, and clamp power-of-two `renderSize >= 1` so `gl.texImage2D` never receives a `0×0` canvas.
  - Eliminate prototype-key collisions in `peers.ts:17,24` and `gesture.ts:339` using `Object.hasOwn` / `Map` (and/or reject prototype-property names in `IdSchema`); strip `s` (zoom) in `Peers.Inbox.receive` (`peers.ts:43-44`) so remote peers cannot resize a victim's own tile; bound `Peers.Inbox.#echo` (`applied`) and `Peers.request` (`moves`) to `MAX_MOVES = 128` (`metadata.ts:115`) so >128 requests cannot permanently break `subscribeJson` for all viewers.
  - Guard `Gesture.#place` (`gesture.ts:363-364,392-395`), `Canvas.relative` (`canvas.ts:241-242`), and `Canvas.page` (`canvas.ts:250-259`) against zero `viewport`/`rect` dimensions so interactions before first resize cannot poison tile velocity/bounds or publish `{"x":null,"y":null}`.
- **Canvas, WebGL rendering, audio meter & lifecycle (`hang/app/src/room/{canvas,space,broadcast,audio,index}.ts`, `gl/{shader,audio}.ts`, `sup.tsx`, `join.ts`):**
  - Fix `Canvas` `ResizeObserver` (`canvas.ts:81,119-138`) to track whether `viewport`/projection have been initialized and check `viewport`/`dpr` in addition to `canvas.width`/`height`, so an initial `300×150` backing buffer no longer leaves WebGL blank.
  - Re-measure `room.space.area` in `sup.tsx:136-146` whenever `props.canvas.viewport` changes (including `Settings.render.scale` DPR changes), and replace the hardcoded toolbar heights in `chat.ts:42`, `status.ts:40-44,134`, and `volume.ts:132` with `room.space.area`.
  - Fix `#rip` depth clipping (`space.ts:569-605`): render fading `#rip` tiles *after* opaque `this.ordered` tiles with `gl.depthMask(false)` (restoring `gl.depthMask(true)` after).
  - Skip viewport clamping and `PADDING` wall force in `Broadcast.step()` (`broadcast.ts:250-281`) when `!this.visible.peek()` so departing Spatial tiles actually fly offscreen.
  - Fix `smooth()` in `hang/app/src/room/audio.ts:5-9` to compute normalized RMS `Math.sqrt(sum / magnitudes.length) / 128` in `[0, 1]` (fixing `gl/audio.ts` `hueToRgb` wrapping, `u_finalAlpha > 1`, `audio.frag` ripple clipping, and `capture.tsx` hue wrap), and rescale its 4x-sensitive consumers together (`hang/app/src/room/space.ts:514` active-speaker threshold `0.05` → `0.0125`, `hang/app/src/controls/prejoin.tsx:81` pre-join mic meter, `hang/app/src/room/gl/audio.ts:33` ring opacity `10 * volume` → `40 * volume`, and `hang/app/src/controls/capture.tsx:512`) so quiet speakers and mic meters keep the same sensitivity.
  - Consolidate `passDrags` (`canvas.ts:24-35`) and `Volume` drag-passthrough + coarse-pointer listeners (`volume.ts:175-191`, `name.ts:74-81`) into one helper that restores `pointerEvents` on `blur` and listens for `matchMedia` `"change"`; reset `document.body.style.cursor = "default"` unconditionally in `Space.#onMouseLeave` (`space.ts:174-182`).
  - Wait for `local.camera.name` to reflect `local.identity` before mounting in `room/index.ts:49-59` so identity startup does not spawn a fading ghost self-tile and wipe `local.camera.location`; clean up compiled shaders/programs/renderers on partial init failure (`gl/shader.ts:86-114`, `space.ts:654-657`); guard `join.ts:31-34` `redial()` fallback against close before microtask fires; update stale `github.com/moq-dev/hang.live` links in `layout/web.tsx:26` and `about.tsx:44`.
- **Mechanical proofs:**
  - Add unit/DOM/property tests for: hostile `video.display` (`0`, negative, `1e6`, `NaN`); prototype-key handles (`"toString"`, `"constructor"`), remote `s` stripping, and `>128` moves capping; `0×0` viewport drags & `300×150` initial `Canvas` resize; `sup.tsx` `room.space.area` sync across DPR/resize; `audio.ts` RMS `[0, 1]` normalization & `gl/audio.ts` HSL bounds; `passDrags` restoration on `blur`; `join.ts` `redial()` close race; and `gl/camera.ts` + `#rip` depth-mask ordering.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`.

## Related

- [Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims](/quest/m2/hang/drop-room-watch-shims.md) - wires spatial audio `pan` once `@moq/watch`/`@moq/room` `0.23.0` publishes
- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - separate upstream-gated HUD cleanup
