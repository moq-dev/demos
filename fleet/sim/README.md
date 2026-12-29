# Fleet simulator

A Godot 4 Forward+ warehouse yard with 6 cars, 5 warehouse robots and 5 drones, all glTF models
with PBR materials. Physics runs at a fixed 30 Hz. Unpiloted agents follow deterministic patrols
with local separation, bounds, and a respawn after 2.5 seconds stuck.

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
| `--capture-dir` | | Save a PNG of each kind of agent and of the yard, then carry on |

A lost worker connection hands every agent back, clears every `estop` and parks the yard. The
newest worker wins. A second simulator refuses a socket that still answers.
