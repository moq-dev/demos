# Fleet simulation assets

The simulator keeps the binary set small and checks every imported model before use. Third-party
models are redistributed under their stated open licences. `fetch_assets.sh` can restore the two
larger upstream files when a checkout is intentionally made source-only.

| Asset | Source URL | Author | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/main/2.0/CesiumMilkTruck | Cesium | CC BY 4.0 | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `vehicle_toy_car.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/main/2.0/ToyCar | Khronos glTF sample contributors | CC BY 4.0 | `9631414db26edc9a4e6dcca7bdedac03c3aa6ba7926b35c6a6125e7d235a5605` |
| `warehouse_robot.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `2278d114492ab768be8e927e4194d84c1f7aeafe5f7fa99d4ba5061f465e485d` |
| `quadcopter_drone.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `fa3299c9523af9841f1cf064d3bfb20b0aa458932260fa9610a8568db4683b2b` |

The two generated models are compact glTF 2.0 PBR meshes authored by the generator in this
repository. Their materials use the metallic-roughness workflow and are deliberately free of
external texture paths. The scene adds spinning rotor nodes and a gimbal mount at runtime.

The yard itself is generated from Godot `MeshInstance3D` PBR materials. It contains asphalt,
painted lane markings, loading docks, warehouse cladding, safety bollards, pallets, signs, and
area lights. No downloaded environment bundle or opaque binary shader is required.

## Re-fetching upstream files

```sh
./fetch_assets.sh
```

The script uses immutable GitHub `raw` URLs and refuses a checksum mismatch. Generated assets are
built with `python3 tools/gen_assets.py` and are deterministic.
