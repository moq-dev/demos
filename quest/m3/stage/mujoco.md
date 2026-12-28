# [M] Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed

## Goal

Ship a headless CPU MuJoCo robotics producer (`stage/mujoco/`, `moq-stage-mujoco`) publishing a live multi-robot bay over the Stage v1 MoQ wire contract—complete with openly licensed articulated robot `.glb` meshes, coarse/fine `.spz` 3D Gaussian Splat bay environment, 30 Hz binary pose/camera streams, interactive anonymous teleop with exclusive per-robot leases, and live MoQ `.hang` video texture support (`--camera-video` on-demand wrist cam or `--video-broadcast` external stream)—verified end-to-end in `<moq-stage>` against a local `moq-relay` with measured bitrate savings recorded in `stage/README.md` and `stage/` linked from root `README.md`.

## Plan

Implementation guidance:
- **Package & runtime (`stage/mujoco/`):**
  - Python 3.12+ package (`pyproject.toml`, `moq_stage_mujoco/`) consuming only published PyPI packages: `mujoco`, `moq-rs>=0.22.1,<0.23` (`import moq`, matching `carla/sim`), and optional `av` for `--camera-video` software H.264 encoding. Reuse `shared/python/` launcher conventions where applicable.
  - Convert MuJoCo's Z-up right-handed coordinates deterministically to Stage v1 Y-up metres (`(x, y, z)_yup = (x, z, -y)_zup` and matching quaternion basis conversion) on both `.glb` export and live `state` publishing, verified by a dedicated round-trip geometry unit test.
- **Robotics scene & licensed assets (`stage/mujoco/ASSETS.md`):**
  - Build a compelling, immediately legible robotics bay with at least two controllable robots so multiple anonymous visitors can interact concurrently:
    1. an articulated 6/7-DoF robot arm with gripper performing autonomous pick-and-place on a workbench (controllable via `ik_target` + gripper), and
    2. a wheeled mobile robot patrolling floor lanes (controllable via `drive` linear/angular velocity),
    plus manipulable tabletop props and a 3D wall monitor / camera frustum surface for the live video texture.
  - Use openly licensed (Apache-2.0 / BSD / MIT / CC0) robot models (e.g., MuJoCo Menagerie assets exported/baked to self-contained `.glb` with coarse + fine LODs) and an openly licensed or synthetically captured/trained compact `.spz` bay environment (coarse ≤ 2 MiB, fine ≤ 12 MiB) so the baked 3DGS bay and dynamic `.glb` robots align accurately in world space.
  - Document every third-party model, texture, and splat source URL, author, license, and SHA-256 checksum in `stage/mujoco/ASSETS.md` (keeping git-tracked binaries lean or reproducibly fetched by checksum).
- **MoQ publishing & demand parking:**
  - Publish `manifest`, content-addressed `assets/{sha256}` tracks (≤ 64 KiB chunks in one finished group, populated on demand / retained), 30 Hz `state` (60 Hz internal MuJoCo physics step, 1 s keyframes + motion-thresholded deltas >0.5 mm / >0.05°), and `status` (`moq.json.SnapshotProducer`, rounded telemetry so parked scenes do not dirty snapshots).
  - Expose published cameras (`director` smoothly orbiting/framing active robots, `arm/wrist`, `rover/front`, `bay/overview`) with `cameraPolicy.allowFreeCam = true`.
  - Park physics and pause `state` ticks when zero subscribers watch `state` or `status`, resuming cleanly from the latest keyframe when a viewer connects.
- **Interactive anonymous teleop:**
  - Discover anonymous control broadcasts under `viewer/stage/{stageName}/{agentId}/{pilotId}` (`control` track, mirroring `carla/sim/moq_carla_sim/publish.py`'s `Drivers` follower).
  - Enforce **exclusive per-agent leases keyed by `(pilotId, publisher identity)`**: 250 ms heartbeat window, 1 s watchdog expiry smoothly returning the robot to its autonomous routine, strict clamping of `ik_target` coordinates to safe workspace bounds (preventing self-collision/runaway explosions) and `drive` axes to `[-1, 1]`, plus instant `estop` and `respawn`.
  - Echo accepted sequence numbers and timestamps in `status` so `<moq-stage>` displays real control RTT.
- **Live MoQ video texture feeds (both modes):**
  - `--video-broadcast <path>`: declare an existing live `.hang` broadcast (e.g. a webcam via `moq.pub` or synthetic test stream) in `manifest.videoTextures` bound to the bay's 3D monitor mesh—requires zero OpenGL/EGL or video encoder inside MuJoCo.
  - `--camera-video`: render the robot's wrist/front camera offscreen at 320×240 @ 15 fps strictly while watched (`track.demand()`), encode Annex-B H.264 in software (`av` / libx264 zerolatency), publish via `moq.media.TrackProducer.video` on `stage/{name}/cam/wrist.hang`, and bind it in `manifest.videoTextures` onto the bay monitor and wrist frustum.
- **Checks, dev recipes & end-to-end verification:**
  - Wire offline Python checks (`ruff`, `pyright`, `pytest` covering coordinate conversion, binary `state` compatibility with `viewer.md` golden fixtures, lease arbitration/hijack prevention/watchdog handback, and demand parking) into `justfile` (`just check-stage`, `just stage-mujoco`).
  - Exercise end-to-end against a local `moq-relay` + `<moq-stage>` in a real browser: verify `.spz` + `.glb` depth compositing, coarse->fine LOD upgrade, camera switching + free-cam unlock, live video texture playback, and interactive IK/drive teleop; capture review screenshots and record measured steady-state `state` kbps + one-time asset MB vs equivalent 1080p30 H.264 in `stage/README.md`, and add `stage/` to the root `README.md` demos table.

## Required

- [Build @moq/demo-stage wire contract and WebGL2 3DGS/glTF/video viewer](/quest/m3/stage/viewer.md) - defines the Stage v1 wire contract, golden vectors, and `<moq-stage>` browser viewer verified end-to-end here

## Related

- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - parallel second engine adapter proving the same wire contract and viewer
