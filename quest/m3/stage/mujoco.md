# [M] Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed

## Goal

Ship a headless CPU MuJoCo robotics producer (`stage/mujoco/`, `moq-stage-mujoco`) publishing a live multi-robot bay over the Stage v1 MoQ wire contract—complete with openly licensed articulated robot `.glb` meshes, coarse/fine `.spz` 3D Gaussian Splat bay environment, 30 Hz binary pose/camera streams, interactive anonymous teleop with exclusive per-robot leases, and live MoQ `.hang` video texture support (`--camera-video` on-demand wrist cam or `--video-broadcast` external stream)—validated offline against `stage/fixtures/` golden vectors in `just ci` and via a local `moq-relay` track-level smoke test (`just stage-mujoco`).

## Plan

Runs in parallel with [`viewer.md`](/quest/m3/stage/viewer.md) and [`godot.md`](/quest/m3/stage/godot.md). Live browser verification against `<moq-stage>`, review screenshots, measured bitrate tables, and root `README.md` linking run in [`acceptance.md`](/quest/m3/stage/acceptance.md).

Implementation guidance:
- **Package & runtime (`stage/mujoco/`):**
  - Python 3.12+ package (`pyproject.toml`, `moq_stage_mujoco/`) consuming only published PyPI packages: `mujoco`, `moq-rs>=0.22.1,<0.23` (`import moq`, matching `carla/sim`), and optional `av` for `--camera-video` software H.264 encoding. Reuse `shared/python/` launcher conventions where applicable.
  - Convert deterministically between MuJoCo's Z-up right-handed coordinates and Stage v1 Y-up metres in both directions—outgoing `.glb` exports, `controllable.bounds`, and world-space `state` poses (`(x, y, z)_yup = (x, z, -y)_zup` with matching quaternion basis conversion), and incoming `ik_target` commands (`(x, y, z)_zup = (x, -z, y)_yup`) before workspace clamping—verified by a dedicated round-trip geometry unit test.
- **Robotics scene & licensed assets (`stage/mujoco/ASSETS.md`):**
  - Build a compelling, immediately legible robotics bay with at least two controllable robots so multiple anonymous visitors can interact concurrently:
    1. an articulated 6/7-DoF robot arm with gripper performing autonomous pick-and-place on a workbench (controllable via `ik_target` + gripper), and
    2. a wheeled mobile robot patrolling floor lanes (controllable via `drive` linear/angular velocity),
    plus manipulable tabletop props and a 3D wall monitor / camera frustum surface for the live video texture.
  - Use openly licensed (Apache-2.0 / BSD / MIT / CC0) robot models (e.g., MuJoCo Menagerie assets exported/baked to self-contained `.glb` with coarse + fine LODs) and an openly licensed or synthetically captured/trained compact `.spz` bay environment (coarse ≤ 2 MiB, fine ≤ 12 MiB) so the baked 3DGS bay and dynamic `.glb` robots align accurately in world space.
  - Document every third-party model, texture, and splat source URL, author, license, and SHA-256 checksum in `stage/mujoco/ASSETS.md` (keeping git-tracked binaries lean or reproducibly fetched by checksum).
- **MoQ publishing & demand parking:**
  - Publish `manifest` (assigning explicit `controllable.agentId` strings such as `"arm"` and `"rover"`), content-addressed `assets/{sha256}` tracks (≤ 64 KiB chunks in one finished group, populated on demand / retained), 30 Hz world-space `state` (keeping the MuJoCo model's native ~2 ms timestep and stepping the required physics substeps per 30 Hz `state` tick so contacts and grasps remain stable; 1 s keyframes + deltas for entities/cameras moved >0.5 mm or >0.05° since the last value sent), and `status` (`moq.json.SnapshotProducer`, rounded telemetry so parked scenes do not dirty snapshots).
  - Expose published cameras (`director` smoothly orbiting/framing active robots, `arm/wrist`, `rover/front`, `bay/overview`) with `cameraPolicy.allowFreeCam = true`.
  - Park physics and pause `state` ticks when zero subscribers watch `state`, `status`, or any producer-owned camera video track (`stage/{name}/cam/wrist.hang`), resuming cleanly from the latest keyframe when a viewer connects.
- **Interactive anonymous teleop:**
  - Discover anonymous control broadcasts under `viewer/stage/{stageName}/{agentId}/{pilotId}` (`control` track, mirroring `carla/sim/moq_carla_sim/publish.py`'s `Drivers` follower).
  - Enforce **exclusive per-agent leases keyed by `(pilotId, publisher identity)`**: 250 ms heartbeat window, 1 s missing-heartbeat watchdog, and 30 s unchanged-command idle timeout smoothly returning the robot to its autonomous routine; strict clamping of inverse-converted `ik_target` coordinates to safe workspace bounds (preventing self-collision/runaway explosions) and `drive` axes to `[-1, 1]`; plus lease-scoped `estop` / `reset_estop` (reported as `estopped: true` in `status` and cleared on release/expiry) and `respawn`.
  - Echo accepted sequence numbers and timestamps in `status` so `<moq-stage>` displays real control RTT.
- **Live MoQ video texture feeds (both modes):**
  - `--video-broadcast <path>`: declare an existing live `.hang` broadcast (e.g. a webcam via `moq.pub` or synthetic test stream) in `manifest.videoTextures` bound to the bay's 3D monitor mesh—requires zero OpenGL/EGL or video encoder inside MuJoCo.
  - `--camera-video`: render the robot's wrist/front camera offscreen at 320×240 @ 15 fps strictly while watched (`track.demand()`), encode Annex-B H.264 in software (`av` / libx264 zerolatency), publish via `moq.media.TrackProducer.video` on `stage/{name}/cam/wrist.hang`, and bind it in `manifest.videoTextures` onto the bay monitor and wrist frustum.
- **Checks, dev recipes & relay smoke verification:**
  - Wire offline Python checks (`ruff`, `pyright`, `pytest` covering bidirectional coordinate conversion, binary `state` and JSON compatibility with `stage/fixtures/` golden vectors from [the Stage v1 contract](/stage/README.md), lease arbitration/hijack prevention/idle timeout/estop-clear/watchdog handback, and demand parking including camera video demand) into `justfile` (`just check-stage`, called from `just check`, plus `just stage-mujoco`). Follow `carla/sim/tests/conftest.py` by stubbing `moq` and `mujoco` in unit tests so `just ci` runs offline without the MuJoCo/MoQ venv.
  - Exercise `moq-stage-mujoco` against a local `moq-relay` verifying live `manifest`, SHA-256 `assets/{sha256}`, 30 Hz binary `state` keyframes/deltas, `status`, demand park/wake, exclusive teleop lease round-trips, and both `--video-broadcast` and `--camera-video` tracks cleanly (real browser `<moq-stage>` visual verification, screenshots, and `stage/README.md` bitrate benchmarks run in [`acceptance.md`](/quest/m3/stage/acceptance.md)).

## Related

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - parallel browser viewer implementing the same Stage v1 contract
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - parallel second engine adapter proving the same wire contract
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - integrates and benchmarks MuJoCo + `<moq-stage>` in a real browser

## Decisions

- Agent: Keep protocol and lease logic dependency-free and load `mujoco`, `moq`, and `av` only at runtime. This lets `just ci` validate the Stage wire contract on hosts without native MuJoCo or a relay.
- Agent: Use the checked-in Stage fixture assets as deterministic CC0 development proxies. Deployments can replace them with the documented Menagerie models and recompute the content-addressed digests without changing the producer.
- Agent: Park physics from a single demand set covering `state`, `status`, and producer-owned camera tracks. A wake increments a generation so the next state frame is a keyframe.

## Validation

- `just check-stage` passed with Ruff, Pyright, and 10 Python tests.
- Stage fixture tests passed through `just ci` with 11 Bun tests and the Python suite.
- `quest gate just ci` reached the repository-wide gate. Rust and CARLA checks passed. The existing JavaScript workspace checks failed because this clean checkout has no installed `tsc` or published `@moq/*` dependencies, and the final CI recipe consequently failed before the web build.
- `PYTHONPATH=stage/mujoco python -m moq_stage_mujoco --duration 0.08` produced a demand-driven 30 Hz offline run and status snapshot.
