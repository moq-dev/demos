# Stage v1 wire contract

A producer publishes a scene at `stage/{name}`. A viewer subscribes to the scene
description and live poses, downloads immutable geometry once, then renders locally.
For example, open `stage/bay`, read [its manifest](fixtures/manifest.json), and
apply [this keyframe](fixtures/state-keyframe.bin) followed by [this delta](fixtures/state-delta.bin).

| Track | MoQ payload | When to read it |
| --- | --- | --- |
| `manifest` | Complete moq-json snapshot | Join and scene changes |
| `assets/{sha256}` | One finished group of raw chunks | Missing geometry and LOD upgrades |
| `state` | Binary frames, keyframe first in each group | Live poses, normally 30 Hz |
| `status` | Complete moq-json snapshot | Telemetry and control acknowledgement |

Use `Timescale::MICRO` (microseconds). Both snapshots use deflate and
`with_deltas(false)`. The JSON examples show decoded values. All numbers must be
finite, all IDs unique within their collection and all references resolved.
`?` marks an optional field, omitted when absent. Stage names, agent IDs and
pilot IDs are nonempty single MoQ path segments. Camera IDs such as `arm/wrist`
are opaque strings.

## Manifest

Use right-handed Y-up metres throughout, including geometry, poses and IK targets.
Cameras look along local −Z with +Y up. For a right-handed Z-up source map
`(x,y,z)` to `(x,z,-y)` and change rotation basis accordingly.
`Vec3` is an XYZ triple, `Box` is `{ min: Vec3, max: Vec3 }` with ordered
corners. A `Transform` is `{ pos: Vec3, quat: [x,y,z,w], uniformScale: number }`
with a unit quaternion and positive scale. Apply scale, then rotation, then translation.
The identity is `{"pos":[0,0,0],"quat":[0,0,0,1],"uniformScale":1}`.

```ts
Manifest = {
  version: 1
  revision: u32
  bounds: Box
  targetHz: number
  cameraPolicy: { defaultCamera: string, allowFreeCam: boolean, freeCamBounds?: Box }
  assets: { [assetId: string]: { kind: "glb" | "spz", lods: { coarse?: AssetRef, fine: AssetRef } } }
  environment: {
    splatAssetId?: string, transform?: Transform, skyColor?: Vec3, ambientIntensity?: number
    directionalLight?: { direction: Vec3, color: Vec3, intensity: number }
  }
  entities: Array<{
    id: u32, name: string, parentId?: u32, assetId?: string
    kind: "static" | "dynamic" | "robot" | "screen"
    proxyBox?: Box, initialTransform: Transform
    controllable?: { agentId: string, kind: "ik_target" | "drive", bounds?: Box }
  }>
  cameras: Array<{
    id: string, label: string, entityId?: u32, localOffset?: Transform
    fovDeg: number, near: number, far: number
  }>
  videoTextures: Array<{
    id: string, targetEntityId: u32, meshName?: string, broadcast: string
    rendition?: string, aspect?: number, frustumCameraId?: string
  }>
}
AssetRef = { track: string, sha256: string, bytes: number }
```

- Start at revision 1 and increase on each change within the broadcast session.
  `bounds` encloses the stage. `targetHz` is the positive state rate, normally 30.
- Allow up to 256 assets, 4096 entities and 1–64 cameras. Entities reference GLB
  meshes. Their optional local `proxyBox` can stand in while geometry loads.
  Parents form an acyclic hierarchy. Parts sharing an agent ID share one robot,
  command kind, workspace and lease. IK bounds are in stage space. List an
  `ik_target` agent's tool centre as its last part, with or without geometry.
  Viewers start their target there, so claiming does not move the robot.
- The environment references an SPZ asset with an optional world transform
  (default identity). Colors are linear RGB triples in [0,1]. Light direction
  points along the rays and intensities are nonnegative.
- Start on `defaultCamera` (a camera ID). Only allow orbit/fly when
  `allowFreeCam` is true, clamped to `freeCamBounds` if supplied. Camera
  projection uses vertical FOV in degrees (0 < FOV < 180) and clip distances
  in metres (0 < near < far).
- Bind a live `.hang` broadcast path on the same connection to a target's named
  mesh or default screen material. With `frustumCameraId`, use a billboard on
  that camera's frustum. Optional `rendition` selects a video rendition and
  `aspect` gives width/height, otherwise use the source aspect. Limit active
  video decoders to four and close them when idle.

## Asset transfer

`sha256` is the 64 lowercase hex digits of SHA-256 over the exact file bytes.
`track` must equal `assets/` followed by that digest. `bytes` is a positive
integer, at most 4 MiB for coarse or 24 MiB for fine. Serve each track on
demand or retain its one finished group. Use no publisher age limit
(`max_age: None`) for immutable assets. Each frame carries 1–65536 raw bytes.
Concatenate in frame order with no prefixes. Stop on excess bytes, require
group completion and exact length, then verify the digest **before decoding**.

Subscribe to coarse before fine and give coarse higher priority. Replace proxies
as each LOD becomes ready. GLB files must be self-contained glTF 2.0 binaries
with embedded buffers and images. Meshopt compression is supported, Draco is
not. Reject external URIs before any resource fetch. SPZ files contain baked Gaussian splats.

## State

Each MoQ frame is one packed little-endian message. Use `max_age: 1 s`.
Offsets below are relative to each structure. All floats are IEEE 754 binary32.
Flags use bit 0 only, with all other bits zero.

| Structure | Offset | Type | Field |
| --- | ---: | --- | --- |
| Header (20 bytes) | 0 | u8 | version = 1 |
| | 1 | u8 | flags (keyframe) |
| | 2 | u16 | reserved = 0 |
| | 4 | u32 | manifestRevision |
| | 8 | u64 | timestampUs, monotonic producer session time |
| | 16 | u16 | entityCount |
| | 18 | u16 | cameraCount |
| Entity (32 bytes) | 0 | u32 | entityId |
| | 4 | f32[3] | pos |
| | 16 | i16[4] | quat |
| | 24 | f32 | uniformScale |
| | 28 | u32 | flags (visible) |
| Camera (36 bytes) | 0 | u16 | cameraIndex, zero-based in manifest order |
| | 2 | u16 | flags (directorActive) |
| | 4 | f32[3] | pos |
| | 16 | i16[4] | quat |
| | 24 | f32 | fovDeg |
| | 28 | f32 | near |
| | 32 | f32 | far |

Read the header, then all entities, then all cameras. Before allocating records,
reject wrong versions, counts above 4096 or 64 respectively, and lengths other
than `20 + 32 * entityCount + 36 * cameraCount` bytes (including trailing data).
Reject invalid reserved bits, duplicate or unknown IDs/indices and invalid values.

Normalize XYZW before encoding. Multiply each component by 32767 and round to
nearest integer, ties away from zero. Decode by dividing by 32767 and
renormalizing the four components together. Reject −32768 and the zero vector.
Rotations q and −q are equivalent. For interpolation, choose the closer sign.

1. Start each group with a full keyframe, at least once per second and on wake
   or revision change. Include every dynamic entity and robot, plus every other
   streamed entity and every independently streamed camera. The keyframe
   defines the streamed sets for that group. Only apply a group with the matching
   manifest revision. Buffer at most the current group while waiting or skip it.
   After loss, a revision change or a malformed frame, wait for a matching keyframe.
2. Every streamed record is an absolute **world** pose. Never compound a parent
   or camera offset onto it. For unstreamed entities compose the parent's current
   world transform with `initialTransform`. For cameras absent from the keyframe
   compose the attached entity's world transform with `localOffset`. Missing
   parents, attachments and offsets act as identity.
3. Deltas replace only included records. Keep all omitted values until replaced
   or the next keyframe. Send a record when displacement exceeds 0.0005 m or
   rotation exceeds 0.05° **since its last sent value**, so small movements
   accumulate. Use Euclidean distance and the shortest rotation angle
   `2 acos(min(1, abs(dot(q1,q2))))` in radians, converted to degrees.
   Normalize and compute this angle in float64 to resolve the threshold.
   Also send changes to scale, visibility, projection or director selection.
   At most one camera is director-active. Send both changed flags for a cut
   and snap to the new view when following the director. To cut to a camera
   outside the streamed set, start a new group with that camera active in
   the keyframe.

## Status and control

[Status](fixtures/status.json) reports the observed tick rate (zero when parked),
whether live demand exists, parking state, an estimated equivalent 1080p30 H.264
rate in decimal kilobits/s, and a lease per controllable agent.

```ts
Status = {
  tickHz: number, demand: boolean, parked: boolean, equivalentVideoKbps: number
  agents: { [agentId: string]: {
    mode: "autonomous" | "piloted", pilotId?: string, estopped?: boolean
    sequence?: number, timestamps?: [Timestamp], workspaceClamped?: boolean
  } }
}
Timestamp = { label: "sent", ts: number }
```

For stage `bay`, Alice controls the arm by publishing
`viewer/stage/bay/arm/alice`. Generally use
`viewer/stage/{stageName}/{agentId}/{pilotId}`, track `control`, maximum age
250 ms. Send **one UTF-8 JSON object in one frame per finished group**.
Each [command](fixtures/control.json) has `type`, `sequence` (increasing positive
JSON safe integer per publication) and `timestamps`, exactly
one entry like `[{"label":"sent","ts":1250000}]`. Use the viewer's monotonic
clock in microseconds (nonnegative JSON safe integer). Reject extra entries,
fields, duplicate JSON keys or other labels before echoing the timestamp.

| Type | Additional fields and effect |
| --- | --- |
| `ik_target` | Numeric `x,y,z` in stage metres and numeric `gripper` clamped to 0 (open) through 1 (closed). Clamp to the safe workspace and report `workspaceClamped`. |
| `drive` | Numeric `linear` (forward positive) and `angular` (positive about +Y). Clamp normalized axes to [−1,1]. |
| `estop` | Hold zero motion and set `estopped`. Ignore movement while stopped. |
| `reset_estop` | Clear the stop. Require fresh movement input. |
| `respawn` | Reset the robot and clear the stop. |

- The first valid command for an available agent takes its exclusive lease.
  Reject malformed, stale, duplicate and wrong-kind commands. Bind ownership to
  **(pilotId, publisher identity)** using the actual publishing instance.
  A second publisher copying a visible pilot ID cannot command, renew or release
  that lease. Spectators read status. While piloted, include the pilot ID and
  echo the latest accepted sequence and timestamps unchanged. Measure RTT on
  the viewer's own clock. Omitted booleans mean false.
- Repeat current input every 250 ms with a fresh sequence and timestamps.
  While stopping, send `estop` on every heartbeat until status confirms
  `estopped` for this lease. Keep heartbeating with `estop` while stopped.
  Send reset or respawn once, then heartbeat with the current safe input.
  Time out after 1 s without a valid heartbeat or 30 s of unchanged input
  (ignore sequence and timestamps). Measure both deadlines on the producer's
  monotonic clock. Stop publishing on idle, pause, hide or teardown.
- Release immediately when the owning publication closes. There is no release
  message. On release or expiry, clear the stop, pending input and pilot fields,
  return smoothly to autonomy and prevent unchanged heartbeats from reclaiming
  an idle lease. Motion during an emergency stop feeds the watchdog but leaves the
  idle deadline unchanged. After idle expiry, neither the repeated stop nor the
  last ignored motion can reclaim the lease. A changed motion can claim a fresh
  lease with the stop cleared.

## Demand

Step physics and publish state while anyone subscribes to `state`, `status`
or any producer-owned camera video track such as `stage/bay/cam/wrist.hang`.
Render camera video only while that feed is watched. Park with zero such
subscriptions, even if manifest, assets or control are in use. Keep lease
deadlines running. Resume with a fresh keyframe when demand returns.

## Offline conformance

Run `bun test stage/fixtures/verify.test.ts` from the repository root or run
`just ci`. All fixtures are local. The JSON files contain decoded snapshots
and an array of separate commands. The status sample follows Alice's IK target
and Bob's drive and stop, before his reset and respawn.

- [State vectors](fixtures/state-vectors.json) pair each binary filename and
  exact byte count with the decoded header, records, signed `quatI16` and
  normalized `quat`. Compare normalized components with floating-point tolerance.
  Each invalid row provides a complete message to reject as inline `hex`
  or a binary `file`. The overflow messages have the exact declared length.
- [Chunk lengths](fixtures/chunks.json) split each `{lod}.{kind}` fixture in
  order. The manifest supplies its digest and total. The synthetic GLBs contain
  a triangle and a quad. Padded JSON places the fine GLB's vertex bytes in the
  second frame. The SPZs contain one and two synthetic splats.

`just stage-differential`, also part of `just ci`, generates valid and hostile
frames and requires the Rust, Python and TypeScript codecs to write the same bytes,
read the same poses and reject the same messages. It also requires both producers
to send the same deltas. Shared control traces compare sanitized commands, lease
handbacks and status echoes with the web schema and a TypeScript reference model.
Search further with `just fuzz-wire 20000 7`, giving the
cases per property and the seed.

Run `just stage-mujoco-test` to include the native workcell and MoQ demand
tests. It installs the worker dependencies in an isolated environment.

To match to the last bit, normalize once in float64 as `q / sqrt(x*x + y*y + z*z + w*w)`,
adding left to right. For a nonzero finite quaternion whose squared length
rounds to zero or infinity, first scale all components by `2^768` or `2^-768`,
respectively. Library helpers such as `Math.hypot` round differently.

## Run it

Each producer runs on a CPU, without a GPU or display. Run every command from
the repository root, one terminal each, starting with a relay and the viewer.

```sh
moq-relay --listen 127.0.0.1:4443 --web-http-listen 127.0.0.1:4443 --listen-tls-generate localhost --auth-public ''
just stage-web
```

The viewer opens `stage/bay`. Add `?broadcast=stage/{name}` for another stage.

**MuJoCo** ([assets](mujoco/ASSETS.md)) publishes an arm and a rover in a splat
bay. `--camera-video` shows the wrist camera on the monitor.

```sh
just stage-mujoco-venv --extra video
just stage-mujoco --connect http://localhost:4443 --camera-video
```

## Live CPU hosting

The supported live producer is the pinned `moq-stage-mujoco` OCI image. It is
CPU-only and must run in Azure Container Apps, an Azure VM, or Cloudflare
Containers. Do not run the live producer on a home machine. Build and check the
same closure used by deployment with `just stage image`. That command loads the
image into Podman and runs `stage-sanity` with `--network none`, so credentials
and relay access are not needed for the check.

The producer reads `MOQ_URL` from the environment. For a local systemd install,
`stage/systemd/install-user-service.sh` creates a mode-600 env file and the
supervisor reads it without putting the JWT in `argv`. The URL's demo-project
JWT needs `publish` on `stage/bay` and its producer-owned wrist track
`stage/bay/cam/wrist.hang`, plus `subscribe` on `viewer/stage/bay/*` for pilot
announcements. It does not need a wildcard publish grant or access to another
demo. Rotate the token when an instance is replaced.

### Azure Container Apps

Use one revision with `moq-stage-mujoco:latest` replaced by an immutable image
digest. Start with 2 vCPU, 4 GiB memory, one replica, and min/max replicas of
one. Set `MOQ_URL` as a Container Apps secret-backed environment variable and
keep ingress disabled because the producer makes an outbound relay connection.
The revision's restart policy is handled by `stage-supervisor` with a bounded
one-to-sixty-second backoff. With ingress disabled, roll back by deactivating
the bad revision and activating or redeploying the previous image digest. Keep
the previous token valid until its producer is serving again, then revoke the
replaced JWT.

### Azure VM

Use a small Linux x86_64 VM with 2 dedicated vCPU and 4 GiB memory. Install
Podman, load the image by digest, and run `stage-supervisor` as a systemd unit
with an env file owned by root (`0600`). Allow outbound UDP/TCP to the relay
and no inbound producer port. Roll back by stopping the unit, restoring the
previous image digest, and restarting it. Keep the previous digest until a
remote smoke has passed.

### Last live deployment (2026-12-30)

Stage has no live producer. Its Azure VM was deallocated on 2026-12-31, and
[m3](../quest/m3/README.md) tracks where it runs next. This records how it ran
until then.

The verified live CPU-only producer ran on Azure VM `stage-mujoco` in resource
group `kixel-demos`, region `westus`, using `Standard_D2as_v6` (2 vCPU, 8 GiB,
x86_64, Ubuntu 24.04 LTS, Podman 4.9.3). Its NSG had no inbound rules and
allowed outbound UDP/TCP only. The VM ran the image built from
`moq-dev/demos@1777a49`, loaded as
`localhost/moq-stage-mujoco@sha256:cd9aef0a59db69eaaa4975ec5faadd1c1c2dda822934803cd73dfb3f776e9314`.
The root systemd unit used that digest and a root-owned mode-600 env file. The
relay token was signed by the dedicated `stage-mujoco-publisher` key with
`kid` `76ad4b66ca2c2050` and the scoped `stage/bay` publish and viewer subscribe
grants described above. No token or private key is stored in this repository.

`https://cdn.kixel.ai/announced/demo` listed `stage/bay` and
`stage/bay/cam/wrist.hang`; the live manifest and status endpoints returned HTTP
200, with idle status reporting `parked: true` and `tickHz: 0`. `just
stage-remote-smoke` using the `stage/web` viewer pointed at the relay
`https://cdn.kixel.ai/demo` passed before and after a rollback drill that
stopped the service, restored the previous image digest, and restarted the unit.
The previous image was kept on the VM as
`localhost/moq-stage-mujoco:previous`.

### Cloudflare Containers

Use one 2-vCPU, 4-GiB container instance in the relay's region and bind the
secret through the platform secret store. Set the container command to the
image entrypoint and keep replicas at one because `stage/bay` has one producer
owner. Roll back by selecting the previous image digest and waiting for the
old instance to drain before revoking its token.

After any deployment, run `just stage-remote-smoke https://<stage-viewer>/`.
It checks the `stage/bay` scene, coarse-to-fine GLB and SPZ upgrades, the
MuJoCo wrist video texture, a claim and release of a spare teleop lease, and
that `<moq-stage>` does not add duplicate `<main>` or `<footer>` landmarks to
its shadow root. A producer with no state, status, or wrist-video subscribers
parks its simulation and encoder. The status snapshot reports `parked: true`
and `tickHz: 0`, which is the demand-parked idle check used by the offline
tests and image sanity command.

**Godot 4** ([details](godot/README.md)) exports a yard with two delivery bots
and a rover from an unmodified headless engine. It also publishes `stage/bay`,
so rename the MuJoCo stage to run both. Here Godot's screen shows MuJoCo's
wrist camera, stretched from 4:3 to 16:9. Without `--serve`, the recipe runs a
smoke test and exits.

```sh
just stage-mujoco --connect http://localhost:4443 --name robots --camera-video
just stage-godot http://localhost:4443 --serve --video-broadcast stage/robots/cam/wrist.hang
```

Either producer binds any live `.hang` broadcast with `--video-broadcast`.

## Live results

Measured in headless Chromium over a local relay on 2026-12-29, following the
director with every robot autonomous. Rates count MoQ payload bytes over 15 s
and exclude transport overhead.

| Scene | State kbps | Video texture kbps | Coarse / fine MB | 1080p30 H.264 kbps | Savings |
| --- | ---: | ---: | ---: | ---: | ---: |
| MuJoCo | 130 | 330 | 0.11 / 0.35 | 6000 | 92% |
| Godot 4 | 36 | 330 | none / 0.06 | 6000 | 94% |

- The H.264 rate is the nominal estimate both producers report in `status`, not
  a measured encode. Savings compare it with state and video together. Without
  the video texture, savings are 98% and 99%.
- The video is MuJoCo's 320×240 wrist camera on both stages. It varies with
  motion, averaging 290 to 350 kbps across runs.
- Assets download once. A MuJoCo viewer fetches 0.45 MB in total, as simple
  parts share one file between levels. Godot exports only fine meshes.
