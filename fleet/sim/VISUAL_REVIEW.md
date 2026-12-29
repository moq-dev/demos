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
d251232fe001f3939b69922236f099e31815aa8d2f622c4f93d378012cf00abc  car_pov.png
942c861a0ddb65ed3bbf012ae283b2329d1d0b3c52fac984cad557c4d90d7187  drone_pov.png
9b1a291744d9c495e06bcaf68ab2e15c721151f59bcc1771d6c06e25a8ca8c4f  robot_pov.png
b196c3be7787b633e89ef7d63cd0bc550206b5986c503f46ea12d7aeb2e3e5d5  yard_overview.png
```

The inspection found visible PBR highlights and shadows on the truck, yard markings, warehouse
docks, robots, and rotorcraft. The source-only checkout does not commit generated capture binaries.
The Fedora host still has no usable Vulkan display surface, so the same command falls back to the
guarded no-render-target path there.

The inspected frames are retained as text-only SVG evidence with embedded JPEG pixels so review
tools can display them without a binary asset diff.

- [`car_pov.svg`](visual-review/car_pov.svg)
- [`drone_pov.svg`](visual-review/drone_pov.svg)
- [`robot_pov.svg`](visual-review/robot_pov.svg)
- [`yard_overview.svg`](visual-review/yard_overview.svg)
