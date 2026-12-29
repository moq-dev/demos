# [S] Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks

## Goal

Exercise both the MuJoCo robotics producer (`stage/mujoco`) and stock headless Godot 4 exporter (`stage/godot`) end-to-end against the full `<moq-stage>` viewer over a local `moq-relay` in a real browser—verifying `.spz` + `.glb` Z-depth compositing, coarse-to-fine LOD upgrades, camera switching + free-cam unlock, live MoQ `.hang` video texture playback, and interactive IK/drive teleop with exclusive leases—capture visual review screenshots, record measured steady-state `state` kbps + asset MB vs equivalent 1080p30 H.264 in `stage/README.md`, and link `stage/` from the root `README.md` demos table.

## Plan

Final convergence quest for [`quest/m3/stage/`](/quest/m3/stage/README.md) (mirroring [`quest/m2/fleet/packaging-and-acceptance.md`](/quest/m2/fleet/packaging-and-acceptance.md)) so [`viewer.md`](/quest/m3/stage/viewer.md), [`video-textures.md`](/quest/m3/stage/video-textures.md), [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md), [`mujoco.md`](/quest/m3/stage/mujoco.md), and [`godot.md`](/quest/m3/stage/godot.md) can build and land independently in parallel first.

Implementation guidance:
- **Live MuJoCo + `<moq-stage>` acceptance (`just stage-mujoco` + local `moq-relay` + browser):**
  - Verify baked `.spz` bay and articulated `.glb` robot meshes align in world space with real Z-depth occlusion, coarse proxies render immediately and upgrade smoothly to fine LODs without flicker, camera switching + unlocked free-cam work cleanly, both `--video-broadcast` and `--camera-video` bind live `.hang` video onto the 3D monitor/wrist frustum, and two simultaneous browser tabs exercise exclusive `ik_target` arm + `drive` rover leases, spectator notices, `E-Stop` / `Resume`, `Respawn`, 1 s watchdog handback, and zero-viewer demand parking.
- **Live stock Godot 4 + `<moq-stage>` acceptance (`just stage-godot` + local `moq-relay` + browser):**
  - Verify unmodified `<moq-stage>` renders the stock `godot --headless` exported `.glb` yard and autonomous delivery bots with zero Godot C++ patches or server GPU, supporting camera switching, free-cam, `--video-broadcast` texture binding, rover `drive` teleop, and demand parking.
- **Benchmarks, review screenshots, and documentation:**
  - Capture review screenshots across both producers (MuJoCo bay overview, close-up arm IK teleop + live monitor video texture, Godot 4 yard overview + rover POV) and fix any cross-component integration paper cuts surfaced during testing.
  - Populate `stage/README.md` with setup instructions for both producers and measured steady-state `state` kbps + one-time coarse/fine asset MB compared against equivalent 1080p30 H.264 video bitrate.
  - Audit `stage/mujoco/ASSETS.md` and `stage/godot/ASSETS.md` license manifests, add a test in each Stage decoder (`stage/web` TypeScript, `stage/mujoco` Python, and `stage/godot/rs` Rust) that loads `stage/fixtures/state-vectors.json` and iterates every row in `invalid`—implementing or fixing any missing record-level validation in each decoder (including full Rust entity/camera record validation in `stage/godot/rs/src/wire.rs` and non-finite/`far = Inf` rejection in `stage/mujoco`) so every decoder passes 100% of the positive and hostile fixtures in `just ci`—add `stage/` to the root `README.md` demos table, and verify `just ci` passes cleanly.

## Required

- [Harden Stage v1 fixtures and align ControlPublisher microsecond timestamps](/quest/m3/stage/contract-hardening.md) - provides the expanded record-level hostile vectors verified across all Stage decoders
- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - provides the core `<moq-stage>` viewer
- [Add live MoQ video textures to @moq/demo-stage](/quest/m3/stage/video-textures.md) - provides live `.hang` video texture rendering in `<moq-stage>`
- [Add interactive robot teleop and 3D IK gizmo to @moq/demo-stage](/quest/m3/stage/teleop-ui.md) - provides interactive IK/drive teleop controls in `<moq-stage>`
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - provides the MuJoCo robotics producer exercised in acceptance
- [Build stock Godot 4 headless stage exporter on the shared MoQ contract](/quest/m3/stage/godot.md) - provides the stock Godot 4 producer exercised in acceptance

## Related

- [Pin fleet Nix/container packaging and run dual-GPU 16-agent acceptance](/quest/m2/fleet/packaging-and-acceptance.md) - companion acceptance gate for the server-rendered H.264 fleet simulator
