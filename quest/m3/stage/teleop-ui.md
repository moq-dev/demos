# [S] Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage

## Goal

Enable anonymous visitors in `@moq/demo-stage` (`stage/web/src/teleop.ts`) to claim exclusive per-robot teleop leases over `viewer/stage/{stageName}/{agentId}/{pilotId}`—dragging a 3D viewport IK target gizmo for `ik_target` robots, driving `drive` robots via WASD/Arrows/Gamepad (taking WASD priority over free-cam while mouse-drag still orbits if unlocked), triggering `E-Stop` / `Resume` (`reset_estop`) and `Respawn`, viewing live control RTT ms, and seeing a clear spectator notice when another pilot holds the lease—verified by offline unit tests in `just ci`.

## Plan

Runs in parallel with [`video-textures.md`](/quest/m3/stage/video-textures.md) (and concurrently with [`mujoco.md`](/quest/m3/stage/mujoco.md) / [`godot.md`](/quest/m3/stage/godot.md)) once core [`viewer.md`](/quest/m3/stage/viewer.md) lands.

Implementation guidance:
- **Teleop controller (`stage/web/src/teleop.ts`):**
  - For entities declaring `controllable: { agentId, kind: "ik_target" | "drive", bounds? }`, publish exclusive lease commands to `viewer/stage/{stageName}/{agentId}/{pilotId}` (`control` track, one JSON command per MoQ group, `maxAge: 250 ms`, 250 ms heartbeat; reusing `@moq-demos/ui/control`'s `ControlPublisher` if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed) matching the Stage v1 wire contract in `stage/README.md` and `stage/fixtures/control.json`.
  - Track per-agent lease state from `status` snapshots: show active pilot ownership vs spectator notice when another pilot holds `agentId`, compute live control RTT ms from echoed `sequence`/`timestamps`, and surface `workspaceClamped` / `estopped` states clearly in the HUD.
- **Interaction & input arbitration:**
  - **`ik_target`:** click-to-select a controllable robot and drag a 3D viewport target gizmo (clamped to `controllable.bounds` in right-handed Y-up metres) plus gripper open/close control.
  - **`drive`:** WASD / Arrow keys and Gamepad API linear/angular velocity control; engage `camera.ts`'s keyboard-ownership hook while holding an active `drive` lease so WASD drives the robot instead of flying the free camera while mouse-drag still orbits if `cameraPolicy.allowFreeCam` is true.
  - **Safety controls:** expose `E-Stop` / `Resume` (`reset_estop`), `Respawn`, and `Release` controls—where `Release` closes/withdraws the viewer's control broadcast (ending the exclusive lease immediately without adding a separate `release` wire message type, matching `stage/README.md` and `stage/fixtures/control.json`) and triggers automatically on idle, unmount, or `<moq-stage>` pause/hide.
- **Offline tests:**
  - Add unit tests in `stage/web/src/teleop.test.ts` covering `control.json` wire conformance, 250 ms heartbeats, lease/spectator state transitions, RTT calculation, `ik_target` bounds clamping, WASD drive-vs-free-cam arbitration, and `estop`/`reset_estop`/teardown cleanup. Verify `just ci` passes.

## Required

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - provides the `@moq/demo-stage` package, Three.js scene picking hooks, and camera WASD-arbitration seam

## Related

- [Add live MoQ video textures to @moq/demo-stage](/quest/m3/stage/video-textures.md) - sibling parallel viewer extension
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the reusable `@moq-demos/ui/control` `ControlPublisher` helper
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - handles `ik_target` arm and `drive` rover leases
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - handles `drive` rover leases
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - exercises interactive teleop end-to-end against both live producers
