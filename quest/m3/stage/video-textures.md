# [S] Add live MoQ video textures to @moq/demo-stage

## Goal

Bind `manifest.videoTextures` entries in `@moq/demo-stage` (`stage/web/src/video.ts`) to live MoQ `.hang` broadcasts over the shared `Moq.Connection` using published `@moq/watch`—rendering live video onto named 3D entity meshes and camera frustum billboards (capped at 4 concurrent decoders), closing every `VideoFrame` cleanly, pausing/unsubscribing whenever the stage is idle, hidden, paused, or the target mesh is disabled, and accounting for active video texture bitrate in the live bitrate HUD.

## Plan

Runs in parallel with [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) (and concurrently with [`mujoco.md`](/quest/m3/stage/mujoco.md) / [`godot.md`](/quest/m3/stage/godot.md)) once core [`viewer.md`](/quest/m3/stage/viewer.md) lands.

Implementation guidance:
- **Video texture manager (`stage/web/src/video.ts`):**
  - For each `manifest.videoTextures` entry (strictly capped at 4 concurrent active decoders; surface excess entries gracefully without leaking decoders), subscribe to the referenced `.hang` broadcast (and optional `rendition`) via published `@moq/watch` on the stage's borrowed `Moq.Connection`.
  - Decode frames into a Three.js texture (`CanvasTexture` / `VideoFrame`), bind onto `targetEntityId`'s named `meshName` material (or its default screen material, or a camera frustum billboard aligned to `frustumCameraId` with `aspect`), and always `.close()` every `VideoFrame` after upload or drop.
  - React cleanly to `manifest` revisions (reconciling added, changed, and removed `videoTextures` entries without recreating unchanged streams) and tear down/pause all subscriptions when `<moq-stage>` becomes idle, off-screen, hidden, paused, or disconnected.
- **Bitrate HUD integration:**
  - Report active video-texture receive kbps into `@moq/demo-stage`'s live bitrate HUD so the combined `state + video textures` readout stays honest when `--camera-video` or `--video-broadcast` is active.
- **Offline tests:**
  - Add unit tests in `stage/web/src/video.test.ts` covering the 4-decoder cap, manifest add/update/remove reconciliation, guaranteed `VideoFrame.close()` on upload/drop/teardown, and idle/hidden/paused unsubscribe behavior, and verify `just ci` passes.

## Required

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - provides the `@moq/demo-stage` package, Three.js scene/entity registry, and bitrate HUD

## Related

- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - sibling parallel viewer extension
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - publishes `--camera-video` and `--video-broadcast` video texture bindings
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - verifies live video texture playback end-to-end against MuJoCo and Godot
