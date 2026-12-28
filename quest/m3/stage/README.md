# Client-rendered 3D stage streaming (robotics & virtual studios)

## Goal

Ship a standalone, embeddable 3D scene-streaming demo (`stage/`, `@moq/demo-stage`) that renders live dynamic 3D worlds on the viewer's GPU instead of server-side video encoding: streaming content-addressed glTF 2.0 meshes and baked `.spz` 3D Gaussian Splat environments over MoQ, 30 Hz binary pose/camera tracks, live MoQ `.hang` video textures bound to 3D surfaces/frustums, and interactive anonymous robotics teleop—proved first by a headless CPU MuJoCo robotics bay and second by a stock headless Godot 4 scene exporter on the same wire contract.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ **Standalone demo (`stage/`) alongside `fleet/`** — Keep [`quest/m2/fleet/`](/quest/m2/fleet/README.md) intact as the real-camera multi-stream H.264 teleop benchmark, and build `stage/` (`@moq/demo-stage`, `<moq-stage>`) as a separate showcase so neither compromises the other and the name never collides with `moq-dev/studio`'s `rs/moq-scene` crate (rejected: pivoting `fleet/` away from server H.264 video encoding; brainstorming first; dropping).
- ✅ **Dynamic glTF 2.0 + baked 3D Gaussian Splats (`.spz`) + live MoQ video textures** — Baked `.spz` environments avoid porting game-engine shaders while giving photorealistic, non-flat spaces; dynamic PBR `.glb` meshes carry articulated robots/props with real Z-depth compositing (`Three.js` + `@sparkjsdev/spark` `SplatMesh`); live MoQ `.hang` video tracks bind onto 3D monitors/frustums via `@moq/watch` so one contract serves both robotics camera feeds and future virtual studio screens (rejected: glTF + video without 3DGS; pure glTF without video textures).
- ✅ **Engine-agnostic wire contract proved by MuJoCo first, then stock Godot 4** — Proves real articulated robotics physics on CPU with zero server GPU (`moq-rs` on PyPI) first, then validates multi-engine portability with stock `godot --headless` (zero C++ engine patches, zero Vulkan video bridge) in parallel once the viewer and wire spec land (rejected: Godot-only first; pure Rust reference producer first).
- ✅ **Manifest-controlled camera policy** — Producer publishes named camera tracks plus `cameraPolicy.allowFreeCam`; robotics stages enable both camera switching and unlocked free-cam orbit/fly, while future `moq-dev/studio` shows can lock viewers to director cuts or unlock orbit per show (rejected: always unlocked; always locked).
- ✅ **Content-addressed MoQ asset tracks (`assets/{sha256}`) with coarse-to-fine LODs** — Keeps demos 100% self-contained behind any `moq-relay` (including localhost/LAN), caches immutable assets at relays, and streams coarse proxies at higher priority for sub-second time-to-first-frame (rejected: HTTP-only URLs; dual MoQ + HTTP fallback in v1).
- ✅ **Interactive anonymous robot teleop in v1** — Viewers can grab an exclusive per-robot lease and steer/drag a 3D IK target or drive a mobile base in MuJoCo (with 250 ms heartbeats, 1 s watchdog handback to smooth autonomy, and spectator mode), following the `(pilotId, publisher identity)` lease contract established in `carla/` and `quest/m2/fleet/` (rejected: view-only v1).
- ✅ **Flexible live video texture binding** — Viewer binds any referenced `.hang` MoQ broadcast to a named 3D surface/frustum; MuJoCo proves this via an optional low-res software-encoded robot POV `.hang` track (`--camera-video`, rendered strictly on demand) OR binding any live external MoQ broadcast (`--video-broadcast`, keeping zero-GL CPU hosts working) (rejected: external test broadcast only).
- ✅ **Keep `moq-dev/studio` integration out of this repo** — This epic ends after proving MuJoCo + stock Godot 4 in `moq-dev/demos`, with a cross-repo follow-up issue filed on `moq-dev/studio` referencing the shared `stage` v1 wire contract (rejected: adding a third Three.js studio-exporter quest inside this epic).

### Shared Stage v1 Wire Contract

All producers (MuJoCo, Godot 4, and future `moq-dev/studio` 3D shows) publish to a broadcast `stage/{name}` using right-handed Y-up metres (glTF 2.0 native; Z-up engines convert on export/publish) and `Timescale::MICRO`:

- **`manifest`** (`moq-json` snapshot, `with_deltas(false)`, deflate):
  - `version: 1`, `revision: u64`, `bounds: { min, max }`, `targetHz: number`.
  - `cameraPolicy: { defaultCamera: string, allowFreeCam: boolean, freeCamBounds?: Box }`.
  - `assets`: map of `assetId -> { kind: "glb" | "spz", lods: { coarse?: AssetRef, fine: AssetRef } }` where `AssetRef = { track: string, sha256: string, bytes: number }` (bounded: max 256 assets, max 4 MiB coarse / 32 MiB fine; `.glb` must be self-contained binary with zero external URIs).
  - `environment`: `{ splatAssetId?: string, transform?: Transform, skyColor?: [number, number, number], ambientIntensity?: number, directionalLight?: { direction, color, intensity } }`.
  - `entities`: `[{ id: u32, name, parentId?, assetId?, kind: "static" | "dynamic" | "robot" | "screen", proxyBox?: Box, initialTransform: Transform, controllable?: { kind: "ik_target" | "drive", bounds?: Box } }]`.
  - `cameras`: `[{ id: string, label: string, entityId?: u32, localOffset?: Transform, fovDeg: number, near: number, far: number }]`.
  - `videoTextures`: `[{ id: string, targetEntityId: u32, meshName?: string, broadcast: string, rendition?: string, aspect?: number, frustumCameraId?: string }]` (viewer caps active concurrent video decoders at 4).
- **`assets/{sha256}`** (immutable binary tracks): one finished MoQ group of ordered ≤ 64 KiB frames holding exact bytes matching `sha256`. Producers populate on demand (or retain one finished group so relays serve subsequent viewers with zero producer CPU). Viewers subscribe to `coarse` tracks at higher priority than `fine` and verify SHA-256 before decoding.
- **`state`** (binary, little-endian, 30 Hz default, `max_age: 1 s`): each MoQ group begins with a **keyframe** containing every dynamic entity and published camera (group interval 1 s for fast late-join), followed by **delta frames** carrying only changed entities (>0.5 mm / >0.05°) and moving cameras:
  - Header (20 bytes): `version: u8 (1)`, `flags: u8` (`bit 0 = keyframe`), `reserved: u16 (0)`, `manifestRevision: u32`, `timestampUs: u64`, `entityCount: u16`, `cameraCount: u16`.
  - Entity record (32 bytes): `entityId: u32`, `pos: [f32; 3]`, `quat: [i16; 4]` (unit quaternion × 32767), `uniformScale: f32`, `flags: u32` (`bit 0 = visible`).
  - Camera record (36 bytes): `cameraIndex: u16`, `flags: u16` (`bit 0 = directorActive`), `pos: [f32; 3]`, `quat: [i16; 4]`, `fovDeg: f32`, `near: f32`, `far: f32`.
- **`status`** (`moq-json` snapshot, `with_deltas(false)`, deflate): live tick Hz, demand/parked state, per-agent lease state (`agentId -> { mode: "autonomous" | "piloted", pilotId?, sequence?, workspaceClamped? }`), and estimated equivalent 1080p30 H.264 bitrate for the HUD's live bitrate-savings readout.
- **Viewer teleop broadcast (`viewer/stage/{stageName}/{agentId}/{pilotId}`)** (`control` track, one JSON command per MoQ group, `maxAge: 250 ms`):
  - Commands: `ik_target` (`x, y, z, gripper`), `drive` (`linear, angular`), `estop`, `respawn`, plus `sequence` and `timestamps` for RTT echoing.
  - Exclusive lease per `agentId` keyed by `(pilotId, publisher identity)` with 250 ms heartbeats and 1 s watchdog handback to autonomy; spectators reading `status` cannot spoof an active lease.
- **Demand & parking**: producers step physics and publish `state` only while at least one subscriber watches `state` or `status`; at zero subscribers they park cleanly.
- **Embeddability**: `@moq/demo-stage` conforms to `shared/ui/EMBED.md` (`./element` `<moq-stage>` + `./embed`, compact 16:9 stage, borrowed `Moq.Connection`, idle when off-screen/hidden/paused, inherited semantic CSS tokens via private `--_*` aliases with Midnight Tide defaults).

## Related

- [Godot 4 multi-robot, drone, and vehicle fleet simulator](/quest/m2/fleet/README.md) - complementary video-encoded multi-camera teleop demo kept separate from client-rendered 3D stage streaming
- [moq-dev/studio#591](https://github.com/moq-dev/studio/issues/591) - follow-up exploration for publishing 3D virtual production studios from `moq-studio` on the Stage v1 contract
