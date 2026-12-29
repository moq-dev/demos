# [M] Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer

## Goal

Ship the core embeddable browser package `@moq/demo-stage` (`stage/web`, exporting `./element` `<moq-stage>` and `./embed`) implementing the Stage v1 wire codec (verified against `stage/fixtures/`), progressive content-addressed `assets/{sha256}` loading, WebGL2 Three.js + `@sparkjsdev/spark` `.spz` 3DGS and `.glb` depth-composited rendering, manifest-controlled camera switching + free-cam unlock, and live bitrate-vs-video HUD—verified by offline unit/contract tests in `just ci` and a dedicated Playwright fixture smoke recipe (`just stage-smoke`), with clean extension hooks for [`video-textures.md`](/quest/m3/stage/video-textures.md) and [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md).

## Plan

Runs in parallel with [`mujoco.md`](/quest/m3/stage/mujoco.md) and [`godot.md`](/quest/m3/stage/godot.md) once [`contract.md`](/quest/m3/stage/contract.md) lands; live MoQ video textures and interactive robot teleop layer cleanly on top in parallel via [`video-textures.md`](/quest/m3/stage/video-textures.md) and [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md).

Implementation guidance:
- **Wire codec (`stage/web/src/wire.ts`):**
  - Implement strict `zod` validation for `manifest`/`status`/`control` and little-endian binary decoding for `state` enforcing all Stage v1 bounds from `stage/README.md` (max 256 manifest assets, max 4 MiB coarse / 24 MiB fine asset sizes, exact byte-length validation on `state` frames with max 4096 entities / 64 cameras, quaternion renormalization, and buffering the current group's `state` frames capped to one group until a matching `manifestRevision` arrives—or waiting for the next keyframe before applying deltas after a manifest switch).
  - Validate byte-for-byte against the golden positive and hostile vectors committed in `stage/fixtures/`.
- **Progressive asset loader (`stage/web/src/assets.ts`):**
  - Subscribe to content-addressed `assets/{sha256}` tracks over the borrowed `Moq.Connection` (higher MoQ priority for `coarse`, lower for `fine`, generalizing `pointcloud/web/src/tiles.ts`'s priority/slow-link backoff pattern), reassembling ordered frames up to the declared byte cap.
  - Verify SHA-256 matches `AssetRef.sha256` before passing bytes to parsers (using `crypto.subtle.digest("SHA-256", bytes)` in secure contexts and a compact pure-TS SHA-256 fallback so plain-HTTP LAN testing works); reject any `.glb` referencing external URIs (self-contained binary buffers/images only) so untrusted broadcasts cannot trigger ambient HTTP fetches.
  - Render `proxyBox` wireframe/tinted stand-ins on frame 1 so the stage is visible immediately while `.glb` and `.spz` assets stream in, then atomically swap coarse -> fine LODs without visual flicker.
- **Renderer (`stage/web/src/renderer.ts`):**
  - Use `three` + `@sparkjsdev/spark` (`SparkRenderer` + `SplatMesh`, MIT) on WebGL2 with `GLTFLoader` (plus `MeshoptDecoder` / Draco support as needed for `.glb`).
  - Composite opaque `.glb` meshes (`depthWrite: true`) and `.spz` `SplatMesh` (`depthTest: true`) in the same Three.js scene graph so dynamic robots occlude and are occluded by the baked 3DGS environment.
  - Degrade gracefully when a browser/GPU cannot initialize Spark or before `.spz` arrives (continue rendering `.glb` + lighting + proxies cleanly with a non-fatal status badge rather than crashing).
  - Expose clean internal hooks for entity mesh/material binding (used by [`video-textures.md`](/quest/m3/stage/video-textures.md)) and entity raycasting/gizmo attachment (used by [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md)).
- **Camera controller (`stage/web/src/camera.ts`):**
  - Smoothly interpolate world-space `state` poses (SLERP quaternions + LERP positions) between ticks without compounding `parentId`/`localOffset` and without rubber-banding on hard director camera cuts (`cameraIndex` switch snaps immediately).
  - Honor `cameraPolicy`: show a camera-switcher pill for all published cameras (`Director`, robot POVs, overview); enable drag-orbit/pan/WASD free-cam only when `cameraPolicy.allowFreeCam` is true (clamped to `freeCamBounds` if specified), showing a subtle locked indicator when false. Expose a clean keyboard-ownership predicate (e.g., `wasdCaptured`) so [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) can take over WASD during an active `drive` lease while leaving mouse-drag orbit active.
- **Embeddable element & HUD (`stage/web/src/element.ts`, `stage/web/src/embed.ts`):**
  - Follow `shared/ui/EMBED.md` verbatim: `<moq-stage>` custom element (`url`, `broadcast`, `compact`, `paused`, borrowed `connection`, idle when off-screen/hidden/paused, inherited semantic CSS tokens via `--_*` aliases with Midnight Tide defaults, never declaring `--color-*`/`--font-*` on `:host`).
  - Include a compact live bitrate HUD comparing live incoming scene kbps (state + active media tracks) and cached one-time asset MB against equivalent 1080p30 H.264 video bitrate so the reduced-bitrate advantage is legible in five seconds.
- **Workspace wiring & tests:**
  - Add `stage/web` (`@moq/demo-stage`) to root `package.json` (`workspaces` and `scripts.build`), root `justfile` (`check-js`, `build`, `just stage-web`, plus a separate `just stage-smoke` Playwright recipe kept out of `just ci` per [`quest/m2/browser-tests-fresh-checkout.md`](/quest/m2/browser-tests-fresh-checkout.md)), and the exports table in `shared/ui/EMBED.md`.
  - Add offline unit tests (`bun test`) covering wire encode/decode round-trips against `stage/fixtures/`, hostile-input/SHA-256/size rejection, coarse->fine LOD swap, out-of-order keyframe/manifest buffering, camera policy lock/unlock + director cut snapping, and `shared/ui/EMBED.md` idle/lending/theme contracts, plus a standalone local fixture mode exercised by `just stage-smoke` in headless Chromium without needing MuJoCo or Godot installed.

## Required

- [Define Stage v1 wire specification and golden binary/JSON test vectors](/quest/m3/stage/contract.md) - provides the canonical `stage/README.md` wire contract and `stage/fixtures/` golden vectors

## Related

- [Add live MoQ video textures to @moq/demo-stage](/quest/m3/stage/video-textures.md) - parallel viewer extension binding `.hang` streams onto 3D surfaces and frustums
- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - parallel viewer extension adding exclusive teleop leases and 3D IK/drive controls
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - parallel robotics producer targeting the same Stage v1 contract
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - parallel game-engine producer targeting the same Stage v1 contract
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - exercises the full viewer against both live producers
