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

The four views were rendered and inspected on the `desktop` Radeon Vulkan host with Godot
4.4.1 Forward+. The capture set was written to `/var/tmp/fleet-captures` and has these SHA-256
digests.

```text
daefcc16af16e0d45d205ae49a1dd9fd6d1a8162848160f0192015d56d9a0cc0  car_pov.png
c4510f0bd8b922eb907d846ef5a709973400bd3cfb613f8838ce04436cd4924a  drone_pov.png
a371093b0c516adb7e64795e909dc93aec4f2b2e6ed24941ec7ebdd4b5c4b9b4  robot_pov.png
5c8c6713a0343357de67bed135ff31cac77eb7bb93d629884ab87d3f2da4bb11  yard_overview.png
```

The inspection found visible PBR highlights and shadows on the truck, yard markings, warehouse
docks, robots, and rotorcraft. Against the CARLA realism bar, the Forward+ captures pass the
required scene-level checks for lit materials, contact shadows, roadway scale, warehouse context,
and distinct vehicle, robot, and quadrotor silhouettes. The source-only checkout does not commit
generated capture binaries.
The Fedora host still has no usable Vulkan display surface, so the same command falls back to the
guarded no-render-target path there.

The inspected frames are retained as text-only SVG evidence with embedded JPEG pixels so review
tools can display them without a binary asset diff.

- [`car_pov.svg`](visual-review/car_pov.svg)
- [`drone_pov.svg`](visual-review/drone_pov.svg)
- [`robot_pov.svg`](visual-review/robot_pov.svg)
- [`yard_overview.svg`](visual-review/yard_overview.svg)
