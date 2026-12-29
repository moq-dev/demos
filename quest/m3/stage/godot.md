# [M] Build stock Godot 4 headless stage exporter on the shared MoQ contract

## Goal

Prove the Stage v1 wire contract is genuinely engine-agnostic by shipping a stock Godot 4 headless scene exporter (`stage/godot/`, zero C++ engine patches and zero Vulkan video bridge) paired with a thin Rust MoQ publisher (`stage/godot/rs/`, `moq-stage-godot`, using published `moq-net` and `moq-json`) that streams a live Godot 4 robotics/warehouse scene—`.glb` assets exported via Godot's built-in `GLTFDocument`, optional `.spz` backdrop, 30 Hz node/camera transforms, and interactive teleop—validated offline against `stage/fixtures/` golden vectors in `just ci` and via a local `moq-relay` track-level smoke test (`just stage-godot`).

## Plan

Runs in parallel with [`viewer.md`](/quest/m3/stage/viewer.md) and [`mujoco.md`](/quest/m3/stage/mujoco.md) once [`contract.md`](/quest/m3/stage/contract.md) locks the Stage v1 contract and golden vectors (live browser integration against `<moq-stage>` and `stage/README.md` bitrate tables run in [`acceptance.md`](/quest/m3/stage/acceptance.md)). Deliberately contrasts with [`quest/m2/fleet/bridge-gate.md`](/quest/m2/fleet/bridge-gate.md): because the viewer renders the scene client-side, stock `godot --headless` runs on CPU with zero GPU, zero Weston compositor, zero custom engine build, and zero server-side H.264 encoding.

Implementation guidance:
- **Thin Rust MoQ publisher (`stage/godot/rs/`, added to root `Cargo.toml` as `moq-stage-godot`):**
  - Consumes only published `moq-net`, `moq-json`, `moq-tokio`, and `kio` (plus `shared/rs` `ViewerFollower`, `ExclusiveLease`, and `DemandGate` if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed; no private `moq` shims, no direct wall-clock reads outside `kio::clock`).
  - Listens on a local framed loopback TCP or Unix socket speaking a small, documented engine-ingest protocol:
    - Engine sends: `RegisterAsset { asset_id, kind, lod, bytes }` (hashed with SHA-256 and published on `assets/{sha256}`), `SetManifest { ... }`, `PoseFrame { timestamp_us, keyframe, entities, cameras }`, and `Telemetry { ... }`.
    - Publisher sends back: `Demand { active: bool }` (so Godot parks physics when zero viewers watch) and sanitized `TeleopCommand { agent_id, kind, values }` after enforcing **exclusive per-agent leases keyed by `(pilotId, publisher identity)`** with 250 ms heartbeats, 1 s missing-heartbeat watchdog, 30 s unchanged-command idle timeout, and lease-scoped `estop`/`reset_estop` in Rust.
  - Encodes Stage v1 world-space binary `state` frames (verified byte-for-byte against the golden test vectors in `stage/fixtures/` from [`contract.md`](/quest/m3/stage/contract.md), emitting deltas only when an entity/camera moved >0.5 mm or >0.05° since the last value sent) and enforces bounded frame/asset sizes (≤ 4 MiB coarse / ≤ 24 MiB fine) on the ingest socket.
- **Stock Godot 4 scene & GDScript exporter (`stage/godot/project/`):**
  - Runs on unmodified stock Godot 4.7+ (`godot --headless --path stage/godot/project`).
  - Uses Godot's native `GLTFDocument` + `GLTFState` in GDScript to export actor subtrees (`StaticBody3D` / `RigidBody3D` / `CharacterBody3D` meshes, already Y-up right-handed!) to binary `.glb` at startup and register them (plus explicit `controllable.agentId` declarations, an optional pre-baked `.spz` environment file, and `--video-broadcast <path>` surface binding) with `moq-stage-godot`.
  - Runs a lightweight 30 Hz physics/autonomy robotics yard scene (autonomous delivery bots + overhead/follow `Camera3D`s emitting world-space `global_transform` poses + controllable rover accepting `drive`/`estop`/`reset_estop`/`respawn` commands from `moq-stage-godot`), pausing simulation ticks whenever `Demand { active: false }`.
  - Record any third-party CC0/MIT assets in `stage/godot/ASSETS.md` (or build procedural/CC0 low-poly robots cleanly with zero unattributed binaries).
- **Checks & relay smoke verification:**
  - Wire `moq-stage-godot` into root `Cargo.toml` and `just check-rs` (formatting, `clippy -D warnings`, offline unit tests covering Stage v1 binary encoding against `stage/fixtures/` golden vectors, SHA-256 asset track publication, demand park/wake, and exclusive teleop lease enforcement—requiring no Godot binary in `just ci`).
  - Add `just stage-godot` dev/smoke recipe launching `moq-stage-godot` + stock `godot --headless` (via pinned nixpkgs `godot` or `PATH`) against a local `moq-relay`, verifying live `manifest`, exported `.glb` `assets/{sha256}`, 30 Hz `state`, `status`, demand park/wake, and rover teleop lease tracks cleanly (real browser `<moq-stage>` rendering and measured bitrate documentation run in [`acceptance.md`](/quest/m3/stage/acceptance.md)).

## Required

- [Define Stage v1 wire specification and golden binary/JSON test vectors](/quest/m3/stage/contract.md) - defines the Stage v1 wire contract and `stage/fixtures/` golden vectors targeted by this exporter

## Related

- [Build core @moq/demo-stage WebGL2 3DGS, glTF, and camera viewer](/quest/m3/stage/viewer.md) - parallel browser viewer targeting the same Stage v1 contract
- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - parallel robotics producer proving the same wire contract from Python/MuJoCo
- [Run end-to-end Stage 3D browser acceptance and publish bitrate benchmarks](/quest/m3/stage/acceptance.md) - integrates and benchmarks stock Godot 4 + `<moq-stage>` in a real browser
- [Godot 4 multi-robot, drone, and vehicle fleet simulator](/quest/m2/fleet/README.md) - complementary server-rendered H.264 video Godot simulator
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the reusable `shared/rs` `ViewerFollower`, `ExclusiveLease`, and `DemandGate` crate
