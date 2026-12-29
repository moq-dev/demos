# Fleet simulation assets

The simulator keeps the checkout source-only and checks every imported model before use. Third-party
models are regenerated or fetched under their stated open licences. Run `fetch_assets.sh` before
launching the simulator. It verifies the upstream file and regenerates the compact local models.

| Asset | Source URL | Author | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/main/2.0/CesiumMilkTruck | Cesium | CC BY 4.0 | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `vehicle_delivery_van.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `af12ea2ba4ab8e27957558d2edcd4b40bec82f0852050bad6d55e930585bd263` |
| `warehouse_robot.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `f906e631c49fcb101ba39a58364817418cb658fce27521813725116d32027181` |
| `quadcopter_drone.glb` | https://github.com/moq-dev/demos/tree/main/fleet/sim/tools/gen_assets.py | moq-dev | MIT | `b970f1c76e5752e623666cb3ebd6b9d8f87a9ee36c320e316d66cfaf29860e88` |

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
