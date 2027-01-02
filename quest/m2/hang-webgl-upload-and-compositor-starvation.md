# [M] Coalesce Hang WebGL2 uploads, park idle rAF, and fix compositor starvation

## Goal

Eliminate Hang's continuous WebGL2 and compositor burn—coalescing `VideoFrame` uploads into `#render()` via `texSubImage2D`, parking `rAF` when the scene is static, removing redundant 4× MSAA / silent-tile passes / invisible `animate-spin` / ~16 live-canvas `backdrop-filter: blur()` readbacks, retiring departing tiles at `FADE` (`300 ms`), and deleting the `animate.ts` sleep-throttle crutch once software-WebGL decoding is proved to keep up without it.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Link [moq-dev/demos#207](https://github.com/moq-dev/demos/issues/207) as `## Related` rather than `## Closes` until before/after SwiftShader smoke telemetry confirms whether eliminating WebGL2/compositor starvation resolves the intermittent `"Toggle microphone"` stability timeout (rejected: claiming `#207` closed from code inspection alone).
- ✅ Gate deletion of `hang/app/src/room/animate.ts`'s `MAX_REST` sleep throttle on an explicit software-WebGL (SwiftShader) multi-tile decode test proving WebCodecs video decoding stays live without back-to-back rAF starvation (rejected: blindly deleting `animate.ts` without testing software-GPU decode latency).

Physical budget & baseline:
- **Texture uploads (`hang/app/src/room/video.ts:46-51, 174-184`):** `Video.#runFrame` calls `gl.texImage2D` outside `rAF` on every incoming `VideoFrame`, destroying and reallocating GPU texture storage `30–60×/s` per tile (`~110 MB/s` per 720p tile), flooding SwiftShader's command buffer even when rendering at 1–2 fps, and continuing for local camera/screen while `document.visibilityState === "hidden"`. Target: **at most 1 `texSubImage2D` per rendered frame** when `canvas.visible` is true and `frame !== lastUploadedFrame` (`texImage2D` only on init or resolution change).
- **Idle render loop (`hang/app/src/room/canvas.ts:187-205`, `space.ts:327, 456-531`):** Runs `60–120 Hz` forever whenever `>= 1` tile exists (even static `grid`/`speaker` with cameras off), and `background.frag` shades `1.5×` scaled full-screen `sin`/`hsl2rgb` noise at 60–120 fps (`~500M` frag/s at 1080p DPR=2). Target: **0 draws/s** when static (`grid`/`speaker` with no new frame, fade, motion, or audio change); draw only on frame arrival (`<= 30 fps`) in video-only `grid`/`speaker`.
- **WebGL2 pipeline (`gl/context.ts:20-25`, `gl/audio.ts:30-56`, `gl/border.frag:24-36`, `gl/shader.ts:44-66`):** `antialias: true` allocates 4× MSAA renderbuffers (~132 MB at 1080p DPR=2) + full-screen resolve despite 100% SDF fragment anti-aliasing; silent tiles execute full `AudioRenderer` draw calls only to `discard` every fragment; `TileShader.begin` rebinds programs and re-uploads `u_projection` `3N` times/frame; `border.frag` overdraws 100% of tile interiors. Target: `antialias: false`, 0 silent-tile audio draw calls, 1 `useProgram`/layer (`u_projection` only on resize) or merged single-pass tile shader (cutting `3N + 1` → `N + 1` draw calls, zero interior overdraw).
- **Compositor starvation (`status.ts:107-115`, `chat.ts:29`, `controls/{capture,actions,chat}.tsx`, `layout/{app,status}.tsx`, `components/stream.tsx`):** Every healthy remote tile runs an infinite 60 fps CSS `animate-spin` on an `opacity: 0` icon (`status.ts:114`); ~16 `backdrop-blur-sm/md` layers (including hidden `opacity-0` per-tile chat bubbles) force Skia/SwiftShader backdrop readbacks + 2-pass Gaussian blurs over the live WebGL canvas every frame. Target: **0 invisible CSS animations** and **0 live-canvas `backdrop-filter` readbacks** (use crisp semi-opaque surfaces such as `bg-black/75`, reserving blur at most for mounted static modals).
- **Departure sleep crutch (`space.ts:392-404`):** `Clock.sleep(1s)` keeps invisible departing tiles' decoders, textures, physics, and 3 GL draw calls alive for `700 ms` after the `300 ms` `FADE` finishes. Target: retire `#rip` tiles immediately at `FADE` (`300 ms`).

Implementation guidance:
- Track `lastUploadedFrame` and `(lastW, lastH)` per tile in `video.ts`; perform the upload inside `#render()` only when `canvas.visible` and dirty, using `gl.texSubImage2D` when dimensions match.
- Add a dirty/demand state machine to `Canvas`/`Space` driven by new `VideoFrame` availability, active opacity/video fade, active physics/deform motion, audio ring/speaker change, layout/resize/avatar change, or active spatial background animation (parking `rAF` to `0 Hz` when clean). **Decouple audio sampling (`tile.audio.tick()`) and `Speaker.update` (`space.ts:541-549`) from the WebGL render loop** onto a lightweight timer that runs only while any tile has an active `AnalyserNode`, waking rendering whenever active speaker, speaking ring, or mic meter state visibly changes—so parking `rAF` in camera-off speaker/grid layouts never stalls active-speaker switching or the mic meter.
- Remove `antialias: true` in `gl/context.ts:22`; skip `AudioRenderer` when `opacity <= 0.01`; bind each shader program once per layer and upload `u_projection` on resize (or merge border + audio + broadcast into one tile shader if cleaner and faster); eliminate interior overdraw in `border.frag`.
- Remove `animate-spin` when `now?.kind !== "buffering"` (`status.ts:114`), replace live-canvas `backdrop-blur-*` surfaces (especially `chat.ts:29`) with semi-opaque surfaces, and retire `#rip` tiles at `FADE` (`300 ms`).
- **Measurement & hillclimb gate:** Measure before/after frame time (p50/p95/p99), GPU upload count, idle `rAF` rate, and SwiftShader two-peer smoke step duration (`just hang-smoke`, `just hang-test-media`, plus a multi-tile software-WebGL decode latency check). Delete `animate.ts` only after the software-WebGL decode check proves decode keeps up without `MAX_REST`; revert any sub-change without a measured gain.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`. Visually inspect spatial, grid, and speaker layouts (rounded edges, audio rings, overlays) to confirm zero visual regression after disabling MSAA and `backdrop-blur`.

## Related

- [moq-dev/demos#207](https://github.com/moq-dev/demos/issues/207) - Hang smoke `"Toggle microphone"` stability timeout under SwiftShader contention
- [Eliminate Hang forced DOM reflows and batch tile overlays](/quest/m2/hang-dom-layout-and-overlay-batching.md) - sibling Hang DOM/layout hot-path quest
- [Fix Hang audio-meter sub-step churn and live datagram timer/Zod overhead](/quest/m2/hang-audio-meter-and-live-datagrams.md) - sibling Hang audio/datagram hot-path quest
