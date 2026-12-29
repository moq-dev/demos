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
a3f4b48bac52d17b56d97c5058b33336b3f02fb49ac4728e11cc15990061cdad  car_pov.png
27fae125d83f4ce8f74d2f84df460f1bd0550fbfcb14361025364984f3f2319a  drone_pov.png
0de61893067d72351bd847319d46a985bda6fe974db71dc37b621c6820dfc6fd  robot_pov.png
658eddf1704916429fa6645d0da00fdc035f3ec24e41ea5b00c1e72bd3200df4  yard_overview.png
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
