# Fleet simulation assets

The simulator keeps the checkout source-only and checks every imported model before use. Third-party
models are fetched under their stated open licences. Run `fetch_assets.sh` before launching the
simulator. It verifies every upstream file before moving it into `assets/`.

| Asset | Source URL | Author | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck | Cesium | CC BY 4.0 | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `robot_transport.gltf` | https://github.com/capnm/b8TransportRobot/tree/88be2df0603d9d492d36973b1b3584769349e7ae/gltf | Martin Capitanio | CC BY 4.0 | `928034b4fa2155016fc36bc622f78dd8999f082c2d7ab3bf57137828d4f2bd02` |
| `TransportRobot_a-02_tris.bin` | https://github.com/capnm/b8TransportRobot/tree/88be2df0603d9d492d36973b1b3584769349e7ae/gltf | Martin Capitanio | CC BY 4.0 | `9ddc4c6020529e72a8c6ca8c06f4bf09a7204962ca3cf5f4ad4417f6e2313e8d` |
| `quadcopter_aerometric.glb` | https://github.com/JianghuiHu/aerometric/tree/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3 | AEROMETRIC contributors | CC0 1.0 | `7f26120ec5294602da4669595434a9d933eb2426e023de01d1b65da02a7ae422` |

The Cesium truck and AEROMETRIC quadrotor are binary glTF 2.0 PBR models. The transport robot is
the author's glTF 2.0 JSON plus external binary buffer. The truck is used consistently across all
six cars so its dimensions match the yard. The scene adds rotor animation and uses the quadrotor's
gimbal camera mount at runtime.

The yard itself is generated from Godot `MeshInstance3D` PBR materials. It contains asphalt,
painted lane markings, loading docks, warehouse cladding, safety bollards, pallets, signs, and
area lights. No downloaded environment bundle or opaque binary shader is required.

## Re-fetching upstream files

```sh
./fetch_assets.sh
```

The script uses immutable GitHub `raw` URLs and refuses a checksum mismatch.
