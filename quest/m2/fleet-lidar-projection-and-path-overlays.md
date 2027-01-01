# [M] Add RGB+LiDAR projection, minimap sweep, and path/proximity overlay tracks to Fleet

## Goal

Layer real-time sensor fusion and autonomy telemetry onto Fleet's per-agent MoQ sensor foundation: project live 3D LiDAR returns onto the RGB chase camera and 2D MoQ yard minimap, publish an independent on-demand `overlay` track (`fleet/{agentId}/sensors` track `overlay`) carrying planned paths and obstacle-proximity arcs at zero cost when unchecked, and expose `Path/Radar` plus RGB+LiDAR overlay toggles in `<moq-fleet>`'s Track Layer Switcher.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Split the original multi-sensor LiDAR + overlay monolith into two independently landable `[M]` quests: [fleet-sensor-tracks-and-lidar.md](/quest/m2/fleet-sensor-tracks-and-lidar.md) ships per-agent manifests, binary `sensor.sock`, LiDAR-only robots, WebGL2 3D LiDAR view, and the Layer Switcher first (immediately unblocking [retire-pointcloud.md](/quest/m2/retire-pointcloud.md)); this quest adds RGB+LiDAR projection, the minimap LiDAR sweep, and the `overlay` path/proximity track (rejected: keeping both halves in one `[XL]` PR).

Implementation guidance:
- **On-demand `overlay` track (`fleet/WIRE.md`, `fleet/fixtures/`, `fleet/sim/`, `fleet/worker/`):**
  - Declare `"overlay"` in every agent's `sensors` manifest (all 16 agents), extend `sensor_demand` on `sim.sock` with `"overlay": bool`, and wire its `track::Demand` into `Worker::watch` (`DemandGate`) so unsubscribed overlay tracks execute zero path/proximity computation and emit zero bytes.
  - When `overlay` demand is `true` for an agent, send compact JSON updates (`{"type":"overlay","agent":str,"timestamp_us":u64,"path":[...],"proximity":[...]}`) on `sim.sock` at 10–15 Hz carrying the next ~8–12 autonomous waypoints in world metres, 8–12 directional obstacle-proximity sector distances, and active motion state, published to `fleet/{agentId}/sensors` track `overlay` (`max_age: 250 ms`, deflate JSON).
  - Add cross-language golden and hostile JSON vectors for `overlay` in `fleet/fixtures/`, exercised by `fleet/worker`, `fleet/web` (`wire.test.ts`), and `just fuzz-wire`.
- **RGB+LiDAR chase-camera projection & minimap sweep (`fleet/web/`):**
  - On RGB + LiDAR agents (`robot-01`..`robot-03`, `car-01`..`car-06`), allow toggling **LiDAR overlay** on top of the live RGB video view (in addition to solo 3D LiDAR): subscribe to `fleet/{agent}/sensors` track `lidar`, match each LiDAR frame's `timestamp_us` (shifted through the same per-agent worker `Timebase` established in `/quest/m2/fleet-sensor-tracks-and-lidar.md`) to the displayed RGB frame timestamp, project live 3D returns onto a transparent overlay canvas using that LiDAR frame's live chase-camera transform and FOV (`camera_pos`, `camera_quat`, `camera_fov_deg`), and draw the 2D top-down LiDAR sweep directly on the MoQ yard minimap.
  - Unsubscribe immediately when toggled off, switching agents, hiding/pausing, or closing so LiDAR drops back to `0 kbps`.
- **Path & obstacle-proximity overlay rendering (`fleet/web/`):**
  - Add a `Path/Radar` toggle chip (with live `kbps`, showing `0 kbps` / idle when unchecked) to `<moq-fleet>`'s Track Layer Switcher (and inside its `"Layers"` popover at 320–390 px compact touch widths).
  - When toggled on, subscribe to `fleet/{agent}/sensors` track `overlay` and render the planned autonomous path spline on the MoQ minimap plus directional proximity warning arcs on the stage and minimap.
- **Verification & mechanical proofs:**
  - Extend `fleet/sim/tests/sanity.gd` to assert zero overlay emission while `overlay` demand is `false`, valid path/proximity payloads while `true`, and clean demand reset on disconnect/park.
  - Add `fleet/web` unit tests covering LiDAR-over-RGB projection during a hard turn and chase-camera spring-arm pull-in, minimap LiDAR sweep alignment, and `overlay` decode/bounds checks.
  - Update `fleet/web/smoke.ts`, `fleet/web/remote-smoke.ts`, and `fleet/web/layout.ts` to toggle LiDAR overlay and `Path/Radar` on an RGB agent, verify per-track subscribe/unsubscribe, and verify zero overlap in compact/touch layouts.

Verification when executing:
- Run `just ci`, `just fuzz-wire`, `just fleet-headless`, `just fleet-layout-smoke`, `just check-pack-consumer`, and `just fleet-smoke` on a Linux GPU host.

## Hosts

- linux - `just fleet-headless` and `just fleet-smoke` require a Linux GPU host to run Godot overlay generation and full browser smokes

## Required

- [Add per-agent Fleet sensor manifests, on-demand LiDAR track, and LiDAR-only robots](/quest/m2/fleet-sensor-tracks-and-lidar.md) - establishes per-agent sensor manifests, binary LiDAR framing with chase-camera pose, and the Track Layer Switcher UI

## Related

- [Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet](/quest/m4/fleet-thermal-camera-overlay.md) - adds the `Thermal` video layer into the same Track Layer Switcher
