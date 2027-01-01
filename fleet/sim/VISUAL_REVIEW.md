# Fleet visual review

The scene has three chase cameras, a yard overview and a robot side inspection target in `fleet_simulator.gd`. The capture command writes
`car_pov.png`, `drone_pov.png`, `robot_pov.png`, `robot_side.png`, and `yard_overview.png` to
`--capture-dir` after the first rendered frames. Each chase arm pulls in at obstacles. The capture path wakes a parked scene before taking the views.

Run this on a machine with the pinned Forward+ Vulkan renderer and the Fleet bridge module.

```sh
GODOT_BIN=/path/to/patched-godot \
  "$GODOT_BIN" --path fleet/sim --rendering-method forward_plus -- \
  --capture-dir "$PWD/.tmp/fleet-captures" \
  --bridge-socket "${FLEET_BRIDGE_SOCKET:-$XDG_RUNTIME_DIR/fleet-sim/bridge.sock}"
```

## Chase camera inspection

On the RX 9070 with Godot 4.7.2 Forward+, the offset rear views showed the truck box and cab edge,
the robot payload and wheels by the loading docks, and all four drone rotors against the yard.
Backing the truck against the perimeter lifted the camera over the truck with the cyan pilot
beacon still in view. See [the chase camera PR](https://github.com/moq-dev/demos/pull/170) for
the test conditions and costs.

## Historical captures

The digests and SVGs below document the earlier forward-mounted cameras and yard. They predate
the shared layout and cannot be reproduced from the current scene.

The five views were rendered and inspected on the `desktop` Radeon Vulkan host with Godot
4.4.1 Forward+. The capture set was written to `/var/tmp/fleet-captures4` and has these SHA-256
digests.

```text
8f1eec2af5bbe9dab4005d61d5655da2ca69c02131bd12d34f6fb008dc2be4b8  car_pov.png
e88013c0304e47929899a8802c7278ec718522ecbe7070ac3fe895e9949e1883  drone_pov.png
673bc759cee3a0717f1b3e3f237d6c107c4bc988f2bd4ed8c841a7e158fc9a61  robot_pov.png
0b11adf4aa39b413c8c4cf5a7c3457aea807d8558b7067b92cfaf3a45ab076b3  robot_side.png
e03ce6a46f7b4971841b66a1109a7efc58dbf7fb4c9b9a82091d88eabc221ffc  yard_overview.png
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
- [`robot_side.svg`](visual-review/robot_side.svg)
- [`yard_overview.svg`](visual-review/yard_overview.svg)
