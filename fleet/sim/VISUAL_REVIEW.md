# Fleet visual review

The scene has four capture targets in `fleet_simulator.gd` and the capture command writes
`car_pov.png`, `drone_pov.png`, `robot_pov.png`, and `yard_overview.png` to `--capture-dir` after
the first rendered frames. The agent camera mounts follow their bodies, and the capture path wakes
a parked scene before taking the views.

Run this on a machine with the pinned Forward+ Vulkan renderer and the Fleet bridge module.

```sh
GODOT_BIN=/path/to/patched-godot \
  "$GODOT_BIN" --path fleet/sim --rendering-method forward_plus -- \
  --capture-dir "$PWD/.tmp/fleet-captures" \
  --bridge-socket "${FLEET_BRIDGE_SOCKET:-$XDG_RUNTIME_DIR/fleet-sim/bridge.sock}"
```

This checkout's Fedora host has no usable Vulkan ICD or display surface. The pinned engine's
headless dummy driver therefore returns no render target, and the guarded capture path reports
that limitation while the scene and autonomy checks continue to pass. The GPU bridge acceptance
host remains the required place to inspect the four PNGs against the CARLA realism bar.
