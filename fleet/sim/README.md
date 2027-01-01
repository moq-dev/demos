# Fleet simulator

A Godot 4 Forward+ warehouse yard with 6 cars, 5 warehouse robots and 5 drones, all glTF models
with PBR materials. Physics runs at a fixed 30 Hz. Each front stream follows its vehicle from
above and behind. A cyan roof beacon marks a live pilot. Unpiloted trucks follow one-way loops,
robots pause at loading stops, and drones fly altitude-separated rings. They slow behind traffic
and check for a clear passing lane after 3.25 seconds behind a stopped vehicle. Only a vehicle
trying and failing to move for seven seconds respawns. Respawn searches the lane if home is occupied.

[`yard_layout.json`](yard_layout.json) stores metres in Godot's right-handed Y-up world. Points
and sizes use X, Y, Z order. Lane rectangles use min X, min Z, max X, max Z with a corner radius.
The bounds are the inside edges of the perimeter walls. The flight boundary extends above
the visible walls to the ceiling. Copy layout changes to [the viewer](../web/src/yard_layout.json)
byte for byte. The viewer package includes the file under `src/` without a new public export.

`just fleet dev` runs it with everything it needs, and `just fleet headless` runs
[`tests/sanity.gd`](tests/sanity.gd), which checks the scene and drives it over its worker socket.

To open it in an editor, put the models in place first:

```bash
nix build .#fleet-assets --out-link fleet/sim/assets
```

[`assets.json`](assets.json) pins each model by commit and hash. [`ASSETS.md`](ASSETS.md) records
its license.

## Options

Pass these after `--`:

| Option | Default | Meaning |
| --- | --- | --- |
| `--sim-socket` | `$FLEET_SIM_SOCKET`, then `$XDG_RUNTIME_DIR/fleet-sim/sim.sock` | Socket for poses and commands, see [`WIRE.md`](../WIRE.md) |
| `--bridge-socket` | `$FLEET_BRIDGE_SOCKET`, then `bridge.sock` beside it | GPU bridge socket |
| `--bridge-backend` | `vulkan` | `vulkan` or `nvenc` |
| `--encoder-pairs` | 16 | Most SD and HD encoders to open, each |
| `--capture-dir` | | Write [HD, SD and aerial views](VISUAL_REVIEW.md) offline and exit. Requires cwebp |

A lost worker connection hands every agent back and parks the yard. The
newest worker wins. A second simulator refuses a socket that still answers.
