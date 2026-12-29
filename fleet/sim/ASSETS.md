# Fleet simulation assets

The simulator keeps the checkout source-only and checks every imported model before use. Third-party
models are regenerated or fetched under their stated open licences. Run `fetch_assets.sh` before
launching the simulator. It verifies the upstream file and regenerates the compact local models.

| Asset | Source URL | Author | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/main/2.0/CesiumMilkTruck | Cesium | CC BY 4.0 | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `vehicle_delivery_van.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `2ac93dd45938187c38971cf513d10b8fbaff73b6a3ca4114e1485fb69390c076` |
| `warehouse_robot.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `dcda486a4cf50329e41ab4925bd0274183bd30948b79c5c3172210831ec319d0` |
| `quadcopter_drone.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `e03db40e6f7b76a999880cd81926f6246fff544e73c693d012ff3faaf6192302` |

The two generated models are compact glTF 2.0 PBR meshes authored by the generator in this
repository. Their materials use the metallic-roughness workflow and are deliberately free of
external texture paths. The scene adds spinning rotor nodes and a gimbal mount at runtime.

The generated van, warehouse robot, and quadcopter are the source-authored MIT assets for this
demo. They are intentionally deterministic and self-contained so a clean checkout can reproduce
the exact glTF bytes. Their PBR materials, wheel hubs, sensor mast, gimbal camera, motors, and
rotors are part of the model inventory. The Cesium truck is the external CC-BY reference vehicle.

The yard itself is generated from Godot `MeshInstance3D` PBR materials. It contains asphalt,
painted lane markings, loading docks, warehouse cladding, safety bollards, pallets, signs, and
area lights. No downloaded environment bundle or opaque binary shader is required.

## Re-fetching upstream files

```sh
./fetch_assets.sh
```

The script uses immutable GitHub `raw` URLs and refuses a checksum mismatch. Generated assets are
built with `python3 tools/gen_assets.py` and are deterministic.
