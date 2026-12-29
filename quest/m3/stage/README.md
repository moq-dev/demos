# Client-rendered 3D stage streaming (robotics & virtual studios)

## Goal

Ship a standalone, embeddable 3D scene-streaming demo (`stage/`, `@moq/demo-stage`) that renders live dynamic 3D worlds on the viewer's GPU instead of server-side video encoding: streaming content-addressed glTF 2.0 meshes and baked `.spz` 3D Gaussian Splat environments over MoQ, 30 Hz binary pose/camera tracks, live MoQ `.hang` video textures bound to 3D surfaces/frustums, and interactive anonymous robotics teleop—proved first by a headless CPU MuJoCo robotics bay and second by a stock headless Godot 4 scene exporter on the same wire contract.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ **Standalone demo (`stage/`) alongside `fleet/`** — Keep [`quest/m2/fleet/`](/quest/m2/fleet/README.md) intact as the real-camera multi-stream H.264 teleop benchmark, and build `stage/` (`@moq/demo-stage`, `<moq-stage>`) as a separate showcase so neither compromises the other and the name never collides with `moq-dev/studio`'s `rs/moq-scene` crate (rejected: pivoting `fleet/` away from server H.264 video encoding; brainstorming first; dropping).
- ✅ **Dynamic glTF 2.0 + baked 3D Gaussian Splats (`.spz`) + live MoQ video textures** — Baked `.spz` environments avoid porting game-engine shaders while giving photorealistic, non-flat spaces; dynamic PBR `.glb` meshes carry articulated robots/props with real Z-depth compositing (`Three.js` + `@sparkjsdev/spark` `SplatMesh`); live MoQ `.hang` video tracks bind onto 3D monitors/frustums via `@moq/watch` so one contract serves both robotics camera feeds and future virtual studio screens (rejected: glTF + video without 3DGS; pure glTF without video textures).
- ✅ **Engine-agnostic wire contract proved by MuJoCo first, then stock Godot 4** — Proves real articulated robotics physics on CPU with zero server GPU (`moq-rs` on PyPI) first, then validates multi-engine portability with stock `godot --headless` (zero C++ engine patches, zero Vulkan video bridge) in parallel once the shared wire spec lands (updated by the contract-first split below so both producers run in parallel with `@moq/demo-stage`). The alternatives were starting with Godot alone or a pure Rust reference producer.
- ✅ **Manifest-controlled camera policy** — Producer publishes named camera tracks plus `cameraPolicy.allowFreeCam`; robotics stages enable both camera switching and unlocked free-cam orbit/fly, while future `moq-dev/studio` shows can lock viewers to director cuts or unlock orbit per show (rejected: always unlocked; always locked).
- ✅ **Content-addressed MoQ asset tracks (`assets/{sha256}`) with coarse-to-fine LODs** — Keeps demos 100% self-contained behind any `moq-relay` (including localhost/LAN), caches immutable assets at relays, and streams coarse proxies at higher priority for sub-second time-to-first-frame (rejected: HTTP-only URLs; dual MoQ + HTTP fallback in v1).
- ✅ **Interactive anonymous robot teleop in v1** — Viewers can grab an exclusive per-robot lease and steer/drag a 3D IK target or drive a mobile base in MuJoCo (with 250 ms heartbeats, 1 s watchdog handback to smooth autonomy, and spectator mode), following the `(pilotId, publisher identity)` lease contract established in `carla/` and `quest/m2/fleet/` (rejected: view-only v1).
- ✅ **Flexible live video texture binding** — Viewer binds any referenced `.hang` MoQ broadcast to a named 3D surface/frustum; MuJoCo proves this via an optional low-res software-encoded robot POV `.hang` track (`--camera-video`, rendered strictly on demand) OR binding any live external MoQ broadcast (`--video-broadcast`, keeping zero-GL CPU hosts working) (rejected: external test broadcast only).
- ✅ **Keep `moq-dev/studio` integration out of this repo** — This epic ends after proving MuJoCo + stock Godot 4 in `moq-dev/demos`, with a cross-repo follow-up issue filed on `moq-dev/studio` referencing the shared `stage` v1 wire contract (rejected: adding a third Three.js studio-exporter quest inside this epic).

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ **Contract-first parallel split for `stage/`** — Narrow the shared prerequisite for `@moq/demo-stage`, MuJoCo, and stock Godot 4 to the [Stage v1 contract](/stage/README.md) and golden fixtures, split the 6-subsystem viewer monolith into core [`viewer.md`](/quest/m3/stage/viewer.md) (`[M]`) plus parallel [`video-textures.md`](/quest/m3/stage/video-textures.md) (`[S]`) and [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) (`[S]`), and converge cross-component live browser verification, screenshots, measured bitrate savings, and root `README.md` linking into [`acceptance.md`](/quest/m3/stage/acceptance.md) (`[S]`) (rejected: keeping `viewer.md` as a monolithic `[M]` blocking both producers; extracting `contract.md` without splitting `viewer.md`).

Decided 2026-12-29 (agent, `/quest-plan` autonomous long-term direction — refining PR #70):
- ✅ **Run [`contract-hardening.md`](/quest/m3/stage/contract-hardening.md) (`[XS]`) additively in parallel with `viewer.md` (`#69`), `mujoco.md` (`#71`), and `godot.md` (`#68`)** — Keep `state-overflow-*.bin` intact so in-flight PRs stay unblocked and cross-language fixture readers stay zero-boilerplate; add `sentUs` to `@moq-demos/ui/control`'s `ControlPublisher`, append inline-hex record-level hostile vectors to `stage/fixtures/state-vectors.json` + `verify.test.ts`, and typecheck `verify.test.ts`, gating only [`teleop-ui.md`](/quest/m3/stage/teleop-ui.md) and [`acceptance.md`](/quest/m3/stage/acceptance.md) (rejected: retroactively blocking the 3 active Stage PRs; deleting the 133 KiB overflow blobs to invent a 3-language template-synthesis format).

### Shared Stage v1 Wire Contract

Use the [Stage v1 contract](/stage/README.md) and its golden fixtures for all producers and viewers.

- **Embeddability**: `@moq/demo-stage` conforms to `shared/ui/EMBED.md` (`./element` `<moq-stage>` + `./embed`, compact 16:9 stage, borrowed `Moq.Connection`, idle when off-screen/hidden/paused, inherited semantic CSS tokens via private `--_*` aliases with Midnight Tide defaults).

## Related

- [Godot 4 multi-robot, drone, and vehicle fleet simulator](/quest/m2/fleet/README.md) - complementary video-encoded multi-camera teleop demo kept separate from client-rendered 3D stage streaming
- [moq-dev/studio#591](https://github.com/moq-dev/studio/issues/591) - follow-up exploration for publishing 3D virtual production studios from `moq-studio` on the Stage v1 contract
