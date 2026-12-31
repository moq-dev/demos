# [M] Harden Stage web renderer lifecycle, state sync, and teleop safety

## Goal

Fix the GPU texture/geometry disposal bug on GLB LOD upgrades, add WebGL context-loss recovery and single-renderer reuse, close the unbounded state-buffer DoS and `manifestChanged` wakeup race, fix `DRACOLoader`/GLB validation and teleop `respawn`/`resume`/`claim` bugs in `stage/web/`, and cover the renderer, video-texture, sync, and teleop boundaries with automated tests.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Own one `THREE.WebGLRenderer` per `<canvas>` across manifest revisions (swapping scenes cleanly) and coordinate `VideoTextures` detach *before* `StageRenderer.setAsset()` disposes replaced `proxyBox`/LOD subtrees (rejected: recreating `WebGLRenderer` on every manifest revision and letting `dispose()` destroy shared `Stream.texture` / leak `#restore` geometry).
- ✅ Remove the unconfigured `DRACOLoader` from `stage/web/src/renderer.ts:178` rather than bundling unused Draco WASM decoders (rejected: instantiating `new DRACOLoader()` without `decoderPath` or the guarded `LoadingManager`, which lets untrusted Draco GLBs trigger unguarded network fetches).
- ✅ Add a lightweight `decodeStateHeader()` in `stage/web/src/wire.ts` so `embed.ts` inspects `manifestRevision`/`keyframe` without decoding every 30 Hz state payload twice.

Implementation guidance:
- **Scene graph, WebGL & asset safety (`stage/web/src/{renderer,video,assets}.ts`):**
  - Detach/restore any active `VideoTextures` bindings on an entity *before* `StageRenderer.setAsset()` calls `dispose(previous)` (`renderer.ts:192-200`, `video.ts:192-237`), preventing disposal of shared `Stream.texture`/`Binding.#material` and leaking `proxyBox` geometry/material held in `#restore`.
  - Add `webglcontextlost` (`event.preventDefault()`, pause render loop and video decoders, show degraded status) and `webglcontextrestored` handling in `renderer.ts:87-122,273-299`; reuse a single `WebGLRenderer` across manifest revisions (`embed.ts:146,161`).
  - Harden `rejectExternalGlb` (`assets.ts:52-58`) against `null`/primitive JSON chunks, non-array `buffers`/`images`, and `null` array elements; remove `DRACOLoader` (`renderer.ts:178`).
  - Latch Spark rendering fallback across `coarse` → `fine` SPZ upgrades (`renderer.ts:146-152,283-295`); cancel `decoded()`'s 30 s timeout timer on early completion and dispose GLB scenes that resolve after abort/timeout (`renderer.ts:31-38,178-190`); guard `video.ts:130-136` `project()` against primitives without a `position` attribute and prefer mesh names over ancestor group names in `findMesh()` (`video.ts:154-160`).
  - Evict superseded coarse raw bytes from `assetCache` (`embed.ts:96,151-155`, `assets.ts:195`); detach/retry failed video streams in `video.ts:87-97,346-377` instead of permanently holding 1 of 4 `MAX_VIDEO_DECODERS` slots.
  - Fix `OrbitControls` setup (`renderer.ts:238-260`): attach `change` listener before initial `orbit.update()`, clamp `orbit.target` to `freeCamBounds`, and clamp WASD frame `dt`.
- **State sync & teleop safety (`stage/web/src/{embed,wire,teleop,teleop-view}.ts`):**
  - Bound `pendingForGroup.payloads` by frame count and byte size (`embed.ts:229-292`) and check `manifestRevision` before entering `Promise.race` (using a revision/generation counter rather than replacing `manifestChanged` mid-turn) so simultaneous `pendingFrame` + `manifestChanged` cannot strand a group for 1 s or OOM the tab.
  - Close `statuses` alongside `state` in `embed.ts:179-185` when `manifests` fails so broken viewers do not keep producers awake; use `decodeStateHeader()` (`embed.ts:296,325`) to avoid double decoding at 30 Hz.
  - In `teleop.ts`: reset `this.#gripper = 0` inside `#restart()` on `respawn()` (`teleop.ts:224-227,324-330`); gate `moveTarget`/`setGripper`/`press`/`TargetGizmo`/gripper UI on `#stopping || estopped` instead of optimistically unlocking on `resume()` before producer confirms `reset_estop`; gate only motion claims (the Claim button and `moveTarget`) on `camera.ready` (`teleop.ts:192-194`) so claiming motion never jumps the arm to `initialTransform` while `estop()` can still claim a free robot without a ready camera (preserving `stage/web/src/teleop.test.ts:374`); stop passing `held: true` in `#drive()` (`teleop.ts:314`) past Stage's 30 s idle timeout; avoid running an unconditional 60 Hz RAF in `teleop-view.ts:210-226` when no controllable robots or gamepads are active.
- **Mechanical proofs:**
  - Add unit/DOM tests covering: `StageRenderer` + `VideoTextures` `proxyBox` → `coarse` → `fine` GLB upgrade (verifying shared `Stream.texture` survives and old geometry disposes); `webglcontextlost`/`webglcontextrestored`; malformed GLB fuzzing of `rejectExternalGlb`; Spark fallback latching; simultaneous `pendingFrame` + `manifestChanged` arrival & bounded `pendingForGroup`; `statuses` closure on manifest failure; video stream failure recovery; and `Teleop` `respawn` gripper reset, lost `reset_estop` gating, and pre-ready motion `claim` blocked while pre-ready `estop` still succeeds.

Verification when executing:
- Run `just ci` and `just stage-smoke`.

## Related

- [Fix Stage producer bugs and prove cross-engine wire/lease parity](/quest/m3/stage-producers-and-wire-parity.md) - producer-side Stage fixes and cross-language wire/lease differential tests
- [Harden EmbedElement, ControlPublisher, and shared/ui helpers](/quest/m2/harden-embed-and-control-ui.md) - shared `LeaseClient` and `EmbedElement` fixes
