# Fleet simulation assets

The simulator keeps the checkout source-only and checks every imported model before use. Third-party
models are fetched under their stated open licences. Run `fetch_assets.sh` before launching the
simulator. It verifies every upstream file before moving it into `assets/`.

| Asset | Source URL | Author | License | SHA-256 |
| --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | https://github.com/KhronosGroup/glTF-Sample-Models/tree/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck | Cesium | CC BY 4.0 | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `robot_amr.glb` | https://github.com/MetaSonGi/automotive-factory-twin-world/tree/7377c6ddd11e7ea4c2f4b143d813111f03ff7b4f | Factory Twin World contributors | MIT | `0bf5c1698aca2321afa800e0d071eb7a14b616f8a2ed8c8229a43e96396ecf4a` |
| `quadcopter_aerometric.glb` | https://github.com/JianghuiHu/aerometric/tree/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3 | AEROMETRIC contributors | CC0 1.0 | `7f26120ec5294602da4669595434a9d933eb2426e023de01d1b65da02a7ae422` |

The Cesium truck, Factory Twin World AMR, and AEROMETRIC quadrotor are binary glTF 2.0 PBR models.
The truck is used consistently across all six cars so its dimensions match the yard. The AMR glTF
provides the chassis, deck, and payload, while the simulator adds four PBR tire and hub meshes at
the source model's wheel stations so the compact asset has visible running gear. The scene adds
rotor animation and uses the quadrotor's gimbal camera mount at runtime.

The yard itself is generated from Godot `MeshInstance3D` PBR materials. It contains asphalt,
painted lane markings, loading docks, warehouse cladding, safety bollards, pallets, signs, and
area lights. No downloaded environment bundle or opaque binary shader is required.

## Re-fetching upstream files

```sh
./fetch_assets.sh
```

The script uses immutable GitHub `raw` URLs and refuses a checksum mismatch.
