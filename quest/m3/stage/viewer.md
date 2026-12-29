# [M] Build @moq/demo-stage wire contract and WebGL2 3DGS/glTF/video viewer

## Goal

Author the canonical Stage v1 wire specification (`stage/README.md`) with golden test vectors and ship the embeddable browser package `@moq/demo-stage` (`stage/web`, exporting `./element` `<moq-stage>` and `./embed`) that renders MoQ-streamed glTF 2.0 meshes, baked `.spz` 3D Gaussian Splat environments with real Z-depth compositing, live `@moq/watch` `.hang` video textures on 3D surfaces/frustums, manifest-controlled camera switching + free-cam unlock, interactive robot teleop, and a live bitrate-vs-video HUD—verified by offline unit/contract tests in `just ci` and a dedicated Playwright fixture smoke recipe (`just stage-smoke`).

## Plan

Establishes the shared wire specification and viewer that both [`mujoco.md`](/quest/m3/stage/mujoco.md) and [`godot.md`](/quest/m3/stage/godot.md) build against in parallel.

Implementation guidance:
- **Wire contract & golden fixtures (`stage/README.md` + `stage/web/src/wire.ts`):**
  - Document the full Stage v1 wire format from [`quest/m3/stage/README.md`](/quest/m3/stage/README.md) (tracks, `manifest` schema, chunked content-addressed `assets/{sha256}` framing, binary `state` 20-byte header + 32-byte entity + 36-byte camera records, `status`, and `viewer/stage/{stage}/{agent}/{pilot}` control messages).
  - Implement strict `zod` validation and little-endian binary decoding in `stage/web/src/wire.ts` enforcing hostile-input bounds: max 256 manifest assets, max 4 MiB coarse / 24 MiB fine asset sizes, exact byte-length validation on `state` frames (max 4096 entities, max 64 cameras), quaternion renormalization, and buffering the current group's `state` frames (capped to one group) until a matching `manifestRevision` arrives—or waiting for the next keyframe before applying deltas after a manifest switch—so an out-of-order keyframe on join is never lost.
  - Include deterministic golden fixture vectors (`stage/web/src/fixtures.ts` or JSON/hex test vectors documented in `stage/README.md`) that downstream Python (MuJoCo) and Rust (Godot) producers can validate against.
- **Progressive asset loader (`stage/web/src/assets.ts`):**
  - Subscribe to content-addressed `assets/{sha256}` tracks over the borrowed `Moq.Connection` (higher MoQ priority for `coarse`, lower for `fine`, generalizing the priority/slow-link backoff pattern proved in `pointcloud/web/src/tiles.ts`), reassembling ordered frames up to the declared byte cap.
  - Verify SHA-256 matches `AssetRef.sha256` before passing bytes to parsers (using `crypto.subtle.digest("SHA-256", bytes)` in secure contexts and a compact pure-TS SHA-256 fallback so plain-HTTP LAN testing works); reject any `.glb` referencing external URIs (self-contained binary buffers/images only) so untrusted broadcasts cannot trigger ambient HTTP fetches.
  - Render `proxyBox` wireframe/tinted stand-ins on frame 1 so the stage is visible immediately while `.glb` and `.spz` assets stream in, then atomically swap coarse -> fine LODs without visual flicker.
- **Renderer (`stage/web/src/renderer.ts`):**
  - Use `three` + `@sparkjsdev/spark` (`SparkRenderer` + `SplatMesh`, MIT) on WebGL2 with `GLTFLoader` (plus `MeshoptDecoder` / Draco support as needed for `.glb`).
  - Composite opaque `.glb` meshes (`depthWrite: true`) and `.spz` `SplatMesh` (`depthTest: true`) in the same Three.js scene graph so dynamic robots occlude and are occluded by the baked 3DGS environment.
  - Degrade gracefully when a browser/GPU cannot initialize Spark or before `.spz` arrives (continue rendering `.glb` + lighting + proxies cleanly with a non-fatal status badge rather than crashing).
- **Live MoQ video textures (`stage/web/src/video.ts`):**
  - For each `manifest.videoTextures` entry (capped at 4 concurrent decoders), subscribe to the referenced `.hang` broadcast via published `@moq/watch` on the shared `Moq.Connection`, decode frames into a Three.js texture (`CanvasTexture` / `VideoFrame`), map onto the target entity/mesh material (or camera frustum billboard), and always `.close()` every `VideoFrame` and tear down decoders on idle/disconnect/manifest removal.
  - Pause/unsubscribe video textures when the stage is idle/hidden or when the target mesh is disabled.
- **Camera controller & teleop (`stage/web/src/camera.ts`, `stage/web/src/teleop.ts`):**
  - Smoothly interpolate world-space `state` poses (SLERP quaternions + LERP positions) between ticks without compounding `parentId`/`localOffset` and without rubber-banding on hard director camera cuts (`cameraIndex` switch snaps immediately).
  - Honor `cameraPolicy`: show a camera-switcher pill for all published cameras (`Director`, robot POVs, overview); enable drag-orbit/pan/WASD free-cam only when `cameraPolicy.allowFreeCam` is true (clamped to `freeCamBounds` if specified), showing a subtle locked indicator when false. While the viewer holds an active `drive` lease, WASD/Arrows drive the robot (mouse-drag still orbits if free-cam is unlocked) instead of flying the camera; otherwise WASD moves the free camera.
  - For controllable entities (`controllable.agentId` with `kind: "ik_target"` or `"drive"`), publish exclusive lease commands to `viewer/stage/{stage}/{agentId}/{pilot}` (`control` track, 250 ms heartbeat, reusing `@moq-demos/ui/control` if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed), supporting click-to-select + 3D viewport drag gizmo for `ik_target` and WASD/Arrow/Gamepad for `drive`, plus `E-Stop` / `Resume` (`reset_estop`), `Respawn`, RTT ms readout, and spectator notice when another pilot holds the lease.
- **Embeddable element & HUD (`stage/web/src/element.ts`, `stage/web/src/embed.ts`):**
  - Follow `shared/ui/EMBED.md` verbatim: `<moq-stage>` custom element (`url`, `broadcast`, `compact`, `paused`, borrowed `connection`, idle when off-screen/hidden/paused, inherited semantic CSS tokens via `--_*` aliases with Midnight Tide defaults, never declaring `--color-*`/`--font-*` on `:host`).
  - Include a compact live bitrate HUD comparing live incoming scene kbps (state + active video texture) and cached one-time asset MB against equivalent 1080p30 H.264 video bitrate so the reduced-bitrate advantage is legible in five seconds.
- **Workspace wiring & tests:**
  - Add `stage/web` (`@moq/demo-stage`) to root `package.json` (`workspaces` and `scripts.build`), root `justfile` (`check-js`, `build`, `just stage-web`, plus a separate `just stage-smoke` Playwright recipe kept out of `just ci` per [`quest/m2/browser-tests-fresh-checkout.md`](/quest/m2/browser-tests-fresh-checkout.md)), and the exports table in `shared/ui/EMBED.md`.
  - Add offline unit tests (`bun test`) covering wire encode/decode round-trips, hostile-input/SHA-256/size rejection, coarse->fine LOD swap, out-of-order keyframe/manifest buffering, camera policy lock/unlock + director cut snapping, WASD drive-vs-free-cam arbitration, teleop heartbeat/lease/estop states, and `shared/ui/EMBED.md` idle/lending/theme contracts, plus a standalone local fixture mode exercised by `just stage-smoke` in headless Chromium without needing MuJoCo or Godot installed.

## Related

- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - first real robotics producer targeting this wire contract and viewer
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - second game-engine producer proving multi-engine compatibility on this contract
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the reusable `@moq-demos/ui/control` teleop lease helper
