# Fleet wire contract

[`fixtures/`](fixtures/) pins these messages with golden and hostile examples.

## Simulator and worker

- **Transport & socket path:** Local Unix stream socket (`AF_UNIX`, `SOCK_STREAM`) carrying UTF-8 newline-delimited JSON objects (`\n`). Configured via `FLEET_SIM_SOCKET` / `--sim-socket`, defaulting to `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/sim.sock` (parent directory mode `0700`).
- **Coordinates & units:** Godot right-handed **Y-up** world metres (`+X` right, `+Y` up, `-Z` forward); orientation (`yaw`, `pitch`, `roll`) in **radians**; `speed` in **m/s**. Commands share these axes: drone `vy` climbs and `vz` is negative forward, and positive `steer`, `angular`, and `yaw_rate` turn left (counter-clockwise from above).
- **`fleet/sim` → `fleet/worker` (30 Hz):** `{"type":"pose","seq":u64,"timestamp_us":u64,"parked":bool,"agents":[{"id":str,"kind":"car"|"robot"|"drone","x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64,"cmd_seq":u64|null}]}` where `"cmd_seq"` is `null` while autonomous and echoes the latest accepted command's `cmd_seq` while under teleop so `fleet/worker` can compute control RTT.
- **`fleet/worker` → `fleet/sim`:**
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (clamped `[-1, 1]` / `[0, 1]`)
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
  - `{"type":"control","agent":str,"cmd_seq":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
  - `{"type":"release","agent":str}` (return agent to autonomous patrol), `{"type":"respawn","agent":str}`, and `{"type":"park","active":bool}` (park/wake 30 Hz simulation when zero viewers watch).
- **Disconnect safety:** When the worker's IPC connection closes or drops unexpectedly, `fleet/sim` must immediately zero pending teleop inputs and release every externally controlled agent back to autonomous patrol so a worker crash/restart never leaves a vehicle or drone stuck holding its last command. It then parks until a worker returns. The newest connection wins.

## GPU bridge and worker

The bridge listens on `FLEET_BRIDGE_SOCKET`, by default `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/bridge.sock`.
It registers each camera as stream `{agentId}/{camera}` and carries demand one way and H.264 the
other. [`shared/gpu-bridge/src/protocol.rs`](../shared/gpu-bridge/src/protocol.rs) defines it.

After the unchanged `Hello(1)` exchange, Fleet requests startup data with `Fleet`
(`0x06`, empty body) before opening streams. Godot has registered its cameras by then.
The limited bridge replies with `Limits` (`0x87`, little-endian `u32 hd_max`, `u32 sd_max`,
then a length-prefixed JSON blob containing two Hang H.264 VideoConfigs in SD, HD order).
It sends `Available` (`0x88`, empty body) when one or more permits return after encoding
drains. The worker retries missing grants once per notification and coalesces releases
that race an outstanding reply. Only connections requesting Fleet get these events.
The worker forwards both limits in the existing version 1 status fields. Older workers
may report `null`.

A stream may open before its own camera registers. A limited bridge
answers each valid `Demand` with a status (`0x85`). It sends a separate change (`0x86`, same
body) when a camera change affects admission or the last camera detaches. Both report the
current SD and HD grants. Only replies settle outstanding demand. A track needs a camera
that covers its width and height, and HD can fall back to SD. The unlimited CARLA bridge
uses the same `Hello(1)` and sends neither status event.

## MoQ broadcasts

- `fleet/{agentId}/{camera}.hang` — H.264 renditions `sd` (426×240, map previews) and `hd` (1280×720, focused POV), encoded strictly on demand (0 frames rendered/encoded while unwatched).
- `fleet/status` — broadcast carrying one `status` track (`moq-json` snapshot, `with_deltas(false)`, deflate; when parked, emit one `parked: true` snapshot and publish no further snapshots until demand resumes so `seq`/`timestamp_us` do not churn while idle):
  - `{"version":1,"seq":u64,"timestamp_us":u64,"parked":bool,"capacity":{"hd_active":u32,"hd_max":u32|null,"sd_active":u32,"sd_max":u32|null,"degraded":bool},"agents":[{"id":str,"kind":"car"|"robot"|"drone","cameras":[{"id":str,"video_state":"ok"|"sd_fallback"|"unavailable"}],"pose":{"x":f64,"y":f64,"z":f64,"yaw":f64,"pitch":f64,"roll":f64,"speed":f64},"lease":{"mode":"autonomous"|"piloted","driver_id":str|null,"cmd_seq":u64|null,"cmd_sent_ms":u64|null}}]}`
  - Never expose spoofable lease secrets or raw publisher identities in `fleet/status`.
- `viewer/fleet/{agentId}/{driverId}` — anonymous viewer control broadcast (`control` JSON track, one command per MoQ group, `maxAge: 250 ms`, 250 ms heartbeat) claiming an exclusive lease keyed by `(driverId, publisher identity)` while active and releasing automatically on a 1 s missing-heartbeat watchdog, a 30 s unchanged-command idle timeout, explicit `release`, or disconnect:
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"car","throttle":f32,"steer":f32,"brake":f32}` (`throttle`/`steer` in `[-1, 1]`, `brake` in `[0, 1]`)
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"robot","linear":f32,"angular":f32}` (clamped `[-1, 1]`)
  - `{"type":"control","seq":u64,"sent_ms":u64,"kind":"drone","vx":f32,"vy":f32,"vz":f32,"yaw_rate":f32}` (clamped `[-1, 1]`)
  - `{"type":"release","seq":u64,"sent_ms":u64}`, `{"type":"respawn","seq":u64,"sent_ms":u64}`
