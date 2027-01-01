# Fleet wire contract

[`fixtures/`](fixtures/) pins these messages with golden and hostile examples.

## Simulator and worker

- **Transport & socket path:** Local Unix stream socket (`AF_UNIX`, `SOCK_STREAM`) carrying UTF-8 newline-delimited JSON objects (`\n`). Configured via `FLEET_SIM_SOCKET` / `--sim-socket`, defaulting to `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/sim.sock` (parent directory mode `0700`).
- **Coordinates & units:** Godot right-handed **Y-up** world metres (`+X` right, `+Y` up, `-Z` forward); orientation (`yaw`, `pitch`, `roll`) in **radians**; `speed` in **m/s**. Commands share these axes: drone `vy` climbs and `vz` is negative forward, and positive `steer`, `angular`, and `yaw_rate` turn left (counter-clockwise from above).
- **`fleet/sim` → `fleet/worker` (30 Hz):** `{"type":"pose","seq":u64,"timestamp_us":u64,"parked":bool,"agents":[{"id":str,"kind":"car"|"robot"|"drone","cameras":[str],"sensors":[str],"x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64,"cmd_seq":u64|null}]}` where `"cmd_seq"` is `null` while autonomous and echoes the latest accepted command's `cmd_seq` while under teleop so `fleet/worker` can compute control RTT.
  - The first pose fixes the order of up to 24 agents and their camera and sensor lists. Each agent declares at least one camera or LiDAR. Names must be unique single path segments within the manifest. An empty camera list allocates no bridge stream.
- **`fleet/worker` → `fleet/sim`:**
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (clamped `[-1, 1]` / `[0, 1]`)
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
  - `{"type":"sensor_demand","agent":str,"lidar":bool,"overlay":bool}` replaces both demand flags together. Missing flags are false. Parking or disconnecting clears demand for all agents.
  - `{"type":"release","agent":str}` (return agent to autonomous patrol), `{"type":"respawn","agent":str}`, and `{"type":"park","active":bool}` (park/wake 30 Hz simulation when zero viewers watch).
- **Disconnect safety:** When the worker's IPC connection closes or drops unexpectedly, `fleet/sim` must immediately zero pending teleop inputs and release every externally controlled agent back to autonomous patrol so a worker crash/restart never leaves a vehicle or drone stuck holding its last command. It then parks until a worker returns. The newest connection wins.

## LiDAR frames

The simulator listens on a separate Unix stream socket (`FLEET_SENSOR_SOCKET` / `--sensor-socket`, default `sensor.sock` next to `sim.sock`, mode `0600`). Each little-endian envelope contains a zero-based `u16` agent index in pose order, a `u32` payload length in bytes and one payload. A slow reader can hold up to one pending sweep in the simulator. The simulator skips new sweeps until that write completes.

The v1 payload is little-endian, with an 84-byte header and at most 1,536 ten-byte points (15,444 bytes total). See [the binary fixtures](fixtures/lidar.json).

| Byte offset | Type | Meaning |
| ---: | --- | --- |
| 0 | u8, u8 | Version 1, flags 0 |
| 2 | u64 | Capture time in microseconds, below 2⁵³ |
| 10 | 4 f32 | Sensor origin XYZ and chassis yaw |
| 26 | 8 f32 | Chase camera world XYZ, unit quaternion XYZW and vertical FOV in degrees |
| 58 | 6 f32 | World bounds, minimum XYZ then maximum XYZ |
| 82 | u16 | Point count |
| 84 onward | 3 u16, 4 u8 per point | XYZ normalized to the bounds (0–65535), height in 1/32 m, range scaled to 255 at 55 m, surface (0 asphalt, 1 yard, 2 vehicle), intensity |

LiDAR and video sample the same absolute `CLOCK_MONOTONIC` clock in FleetBridge. The worker shifts both through one timebase per agent and replaces the payload time with the MoQ group start. Parking resets the shared timebase while each track retains its last timestamp to reject regressions. Pose time is a separate simulation clock.

The simulator alternates two sets of watched agents on successive 30 Hz ticks.
Each tick's sweeps split the 1,536-ray budget, keeping each agent at 15 Hz under
steady demand. The viewer projects the nearest of up to five scans within 50 ms
of the painted RGB timestamp using that scan's camera transform. It clears the
projection if no scan matches, including gaps due to backpressure or older simulators.

## Path and proximity

Every agent advertises `overlay`. For each demanded agent the simulator interleaves one
[overlay](fixtures/overlay.json) with poses on `sim.sock` every third physics tick (10 Hz),
skipping updates under backpressure. The worker sends the same JSON object with the
capture time shifted onto the agent's video and LiDAR timebase.

- `version` is 1. Viewers ignore additional fields in v1 and reject unknown versions. The simulator and worker enforce the exact schema.
- `type` is `"overlay"`, `agent` is the manifest ID and `timestamp_us` is an integer in [0, 2⁵³).
- `origin` is the vehicle centre and `yaw` is its heading in radians (±π with 1e-5 float tolerance).
- `state` is `"patrol"`, `"passing"`, `"yielding"` or `"piloted"`. The `path` is empty while piloted. Otherwise it contains ten waypoints, starting with any passing targets and continuing along the lane. The origin and waypoints are world XYZ triples in metres, bounded to ±1000 per axis.
- `proximity` contains twelve distances in [0, 12] metres clockwise from the nose, 30° apart. Each takes the nearest of three horizontal rays from the centre, offset −10°, 0° and +10°. A clear sector reads 12.
- The payload is at most 4,096 UTF-8 bytes. The viewer checks the agent and group start, rejects non-increasing times and expires radar after 300 ms.

## GPU bridge and worker

The bridge listens on `FLEET_BRIDGE_SOCKET`, by default `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/bridge.sock`.
It registers each camera as stream `{agentId}/{camera}` and carries demand one way and H.264 the
other. [`shared/gpu-bridge/src/protocol.rs`](../shared/gpu-bridge/src/protocol.rs) defines it.

A worker may open a stream before a camera registers. A limited bridge
answers each valid `Demand` with a status (`0x85`). It sends a separate change (`0x86`, same
body) when a camera change affects admission or the last camera detaches. Both report the
current SD and HD grants. Only replies settle outstanding demand. A track needs a camera
that covers its width and height, and HD can fall back to SD. The unlimited CARLA bridge
uses the same `Hello(1)` and sends neither status event.

## MoQ broadcasts

- `fleet/{agentId}/{camera}.hang` — H.264 renditions `sd` (426×240, map previews) and `hd` (1280×720, focused POV), encoded strictly on demand (0 frames rendered/encoded while unwatched).
- `fleet/{agentId}/sensors` — independently demanded `lidar` (binary scan if available) and `overlay` (deflate JSON) tracks with one frame per group, `max_age` 250 ms. Only the payload travels over MoQ. Demand wakes the world independently of status or video.
- `fleet/status` — broadcast carrying one `status` track (`moq-json` snapshot, `with_deltas(false)`, deflate; when parked, emit one `parked: true` snapshot and publish no further snapshots until demand resumes so `seq`/`timestamp_us` do not churn while idle):
  - `{"version":1,"seq":u64,"timestamp_us":u64,"parked":bool,"capacity":{"hd_active":u32,"hd_max":u32|null,"sd_active":u32,"sd_max":u32|null,"degraded":bool},"agents":[{"id":str,"kind":"car"|"robot"|"drone","cameras":[{"id":str,"video_state":"ok"|"sd_fallback"|"unavailable"}],"pose":{"x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64},"lease":{"mode":"autonomous"|"piloted","driver_id":str|null,"cmd_seq":u64|null,"cmd_sent_ms":u64|null}}]}`
  - Each agent can additionally include `"sensors":[{"id":"lidar","active":true},{"id":"overlay","active":false}]`. Active means any subscriber wants that track. Missing sensors indicate a camera-only agent. A LiDAR-only robot advertises `"cameras":[]`.
  - The worker requires distinct single-segment agent IDs and single-segment camera names. Names are independent of kind. The browser controller checks these route segments, limits each to 255 UTF-16 code units and requires a non-null `driver_id` exactly while piloted. Invalid status clears playback and controls. The element draws up to 64 roster entries and markers. The headless controller keeps the entire fleet.
  - Never expose spoofable lease secrets or raw publisher identities in `fleet/status`.
- `viewer/fleet/{agentId}/{driverId}` — anonymous viewer control broadcast (`control` JSON track, one command per MoQ group, `maxAge: 250 ms`, 250 ms heartbeat) claiming an exclusive lease keyed by `(driverId, publisher identity)` while active and releasing automatically on a 1 s missing-heartbeat watchdog, a 30 s unchanged-command idle timeout, explicit `release`, or disconnect:
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (`throttle`/`steer` in `[-1, 1]`, `brake` in `[0, 1]`)
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
  - `{"type":"release","seq":u64,"sent_ms":u64}`, `{"type":"respawn","seq":u64,"sent_ms":u64}`
