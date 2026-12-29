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
fe84746275f4c402450dfc022221f37c0ca53eb4ca3e9beceed443c89fe724f5  car_pov.png
673a6915852ad9f26e92f2f898ecb247aa393a70421931254cb912e082bd3f8f  drone_pov.png
4de2f34aeda104a6dc19db965675cc56b44869d941be5614c7dea9ca86d11fa9  robot_pov.png
a785574f9c1cd24a9d941960bb0789326bbd9267d7934b20a63ee5969b3b5f66  yard_overview.png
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
