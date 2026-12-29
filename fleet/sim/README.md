# Godot fleet simulator

`fleet/sim` is the Godot 4 Forward+ producer for the fleet epic. It creates a lit urban warehouse
yard with 16 agents, imported PBR glTF vehicle models, generated PBR warehouse robots and drones,
and deterministic patrol routes. Godot's physics clock is pinned to 30 Hz. Autonomous agents use
fixed waypoint paths, local separation, bounds clamping, and a 2.5 second unstuck respawn.

## Run

Fetch the pinned glTF inventory before the first run. The checkout is source-only and the
script verifies the upstream checksum before generating the compact MIT models.

```sh
./fetch_assets.sh
```

Use the pinned Godot build from the fleet development shell when available.

```sh
GODOT_BIN=/path/to/godot ./check.sh
GODOT_BIN=/path/to/godot "$GODOT_BIN" --path fleet/sim -- \
  --sim-socket "$XDG_RUNTIME_DIR/fleet-sim/sim.sock" \
  --bridge-socket "${FLEET_BRIDGE_SOCKET:-$XDG_RUNTIME_DIR/fleet-sim/bridge.sock}" --bridge-backend vulkan
```

The scene can run headlessly. `check.sh` always runs the offline asset and wire-contract checks,
and runs `tests/sanity.gd` when `GODOT_BIN` or `godot` is present. The sanity check covers the
16-agent mix, fixed rate, teleoperation handback, estop and respawn, disconnect safety, and park.

## IPC

Set `FLEET_SIM_SOCKET` or pass `--sim-socket` to select the endpoint. The default is `${XDG_RUNTIME_DIR:-/tmp}/fleet-sim/sim.sock`. The simulator uses the pinned AF_UNIX NDJSON contract in [`../../quest/m2/fleet/README.md`](../../quest/m2/fleet/README.md). `unix_socket.py` is a tiny stream adapter because
stock Godot 4 does not expose an AF_UNIX listener. It forwards UTF-8 newline-delimited objects
without changing fields, enforces a 256 KiB frame bound, creates the parent with mode `0700`, and
unlinks the socket on exit.

Commands include `control` for car, robot, and drone velocity inputs, `release`, `estop`,
`respawn`, `park`, and `camera`. A dropped worker connection immediately clears teleoperation and
estop state and parks the world. The first `camera` demand changes the matching `SubViewport` from
`UPDATE_DISABLED` to `UPDATE_ALWAYS`. With `FLEET_BRIDGE_SOCKET` or `--bridge-socket`, every `sd` and `hd` viewport is
registered with the `FleetBridge` singleton, which performs the on-demand shared GPU bridge copy.

## Captures

Pass `--capture-dir /absolute/path` to save car, robot, drone, and yard-overview PNGs once the
scene has rendered its first frames. Capture requests are best exercised with a display or a
Forward+ Vulkan host. The capture path is guarded on dummy headless drivers and leaves the process
usable for automation when no render target exists.
