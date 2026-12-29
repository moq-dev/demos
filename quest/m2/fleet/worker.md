# [S] Build Rust fleet teleop relay worker

## Goal

A Rust MoQ fleet worker (`fleet/worker`, added to root `Cargo.toml`) bridges `shared/gpu-bridge`'s on-demand compressed H.264 Unix socket and `fleet/sim`'s NDJSON IPC socket onto a MoQ relay—publishing per-agent `fleet/{agentId}/{cam}.hang` streams driven by `track::Demand`, publishing the `fleet/status` JSON snapshot, enforcing identity-bound exclusive control leases per agent over `viewer/fleet/{agentId}/{driverId}`, and passing offline unit and mock-socket integration tests in `just ci`.

## Plan

Runs in parallel with [`scene.md`](/quest/m2/fleet/scene.md) and [`web.md`](/quest/m2/fleet/web.md) once [`bridge-gate.md`](/quest/m2/fleet/bridge-gate.md) passes; end-to-end live integration against the real Godot simulator and `@moq/demo-fleet` runs in [`packaging-and-acceptance.md`](/quest/m2/fleet/packaging-and-acceptance.md).

Implementation guidance:
- **Crate & dependencies (`fleet/worker`, added to root `Cargo.toml` and `just check-rs`):**
  - Consumes published `moq-net`, `moq-mux`, `moq-json`, `moq-tokio`, and `kio` (plus `shared/rs` `ViewerFollower`, `ExclusiveLease`, and `DemandGate` if [`shared-teleop-primitives.md`](/quest/m2/shared-teleop-primitives.md) has landed; no private `moq` shims, no direct wall-clock reads outside `kio::clock`).
- **GPU bridge & sim IPC wiring:**
  - Bootstrap the catalog from in-band H.264 entries generated at deployment on the target device with `Hardware::config` and `moq_video::encode::Config::probe` for each distinct rendition. Advertise tracks even when temporarily refused. After Open, send subscriber-driven Demand without waiting for Config. Verify each first IDR's Config matches its catalog entry before publishing. Test with a mock bridge that sends no Config until demand and none for refused tracks.
  - Connect to `shared/gpu-bridge`'s Unix socket to toggle `sd` (426×240) and `hd` (1280×720) camera demand strictly from `moq_net::track::Demand` and republish Annex-B H.264 packets onto `fleet/{agentId}/{cam}.hang` (reporting encoder-capacity `Admission` downgrades/refusals into `fleet/status` `capacity` and per-camera `cameras[].video_state`).
  - Keep subscriber demand distinct from the bridge grant. While a subscribed camera is refused or downgraded, reissue its requested mask until fully admitted, even without subscriber changes. Use the existing 30 Hz pose updates to renew one pending camera per tick in round-robin order, waiting for its previous Status before renewing. Stop on admission or unsubscribe and send zero demand immediately on park. This covers draining slots after a camera switch or reconnect without a busy loop.
  - Connect to `fleet/sim`'s Unix-socket NDJSON IPC per the pinned contract in [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md) (`FLEET_SIM_SOCKET` / `--sim-socket`), sending `park` when zero viewers watch `fleet/status` or any camera track and waking immediately on subscriber demand.
- **Status & exclusive teleop lease arbitration:**
  - Publish broadcast `fleet/status` with its `status` track (`moq-json` snapshot, `with_deltas(false)`, deflate) matching the pinned schema in [`quest/m2/fleet/README.md`](/quest/m2/fleet/README.md) (emitting one `parked: true` snapshot on park and publishing no further snapshots while parked), echoing accepted `cmd_seq` and `cmd_sent_ms` for control RTT without exposing spoofable lease secrets or raw publisher identities.
  - Follow anonymous viewer control broadcasts under `viewer/fleet/{agentId}/{driverId}` (`control` track), enforcing **exclusive control leases keyed by `(driverId, publisher/broadcast identity)`** (matching `carla/sim/moq_carla_sim/drive.py` so a spectator reading `fleet/status` cannot hijack an active lease by publishing at the same `{driverId}` path; 250 ms heartbeats, 1 s missing-heartbeat watchdog, and 30 s unchanged-command idle timeout returning the agent smoothly to autonomy via `release`, clamped controls per `car`/`robot`/`drone`, lease-scoped `estop` auto-clearing on release/expiry/respawn).
- **Offline verification:**
  - Verify against mock GPU-bridge and mock NDJSON IPC Unix-socket servers in `cargo test` (`just check-rs` / `just ci`) covering lease arbitration, spoofing rejection, 1 s watchdog expiry, 30 s unchanged-command idle handback, spectator downgrade, `estop` auto-clear, `cmd_seq`/`cmd_sent_ms` RTT echo, demand park/wake (including snapshot quiescence while parked), and per-camera capacity degradation reporting. Have the mock bridge refuse or downgrade a new camera while the previous encoder drains, then grant the same demand after release. Verify recovery without another subscriber change, fair progress across pending cameras, and no renewals after admission, unsubscribe or park.

## Required

- [Prove Godot 4 SubViewport zero-copy handoff to published moq-video](/quest/m2/fleet/bridge-gate.md) - gates promotion of the Godot 4 fleet architecture and delivers the shared GPU bridge video socket contract

## Related

- [moq-dev/demos#21](https://github.com/moq-dev/demos/issues/21) - fleet simulator implementation plan
- [Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots](/quest/m2/fleet/scene.md) - parallel simulator implementation speaking the same NDJSON IPC contract from `quest/m2/fleet/README.md`
- [Build embeddable @moq/demo-fleet web player](/quest/m2/fleet/web.md) - parallel browser player speaking the same `fleet/status` and `viewer/fleet` MoQ contract
- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - provides the shared `shared/rs` `ViewerFollower`, `ExclusiveLease`, and `DemandGate` helpers
