# Fleet simulation assets

The checkout holds no third-party models. [`assets.json`](assets.json) pins each one to an upstream
commit and SHA-256, and `nix build .#fleet-assets` fetches exactly those files.
[`tests/contract_test.py`](tests/contract_test.py) fails `just ci` if the scene loads a model that is
missing here or if a licence is not CC0 1.0, MIT or CC BY 4.0.

Audited 2026-12-29 against the licence file or statement beside each model at its pinned commit:

| Asset | Source | Author | License | Evidence | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| `vehicle_cesium_milk_truck.glb` | [CesiumMilkTruck](https://github.com/KhronosGroup/glTF-Sample-Models/tree/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck) | Cesium | CC BY 4.0 | [README](https://github.com/KhronosGroup/glTF-Sample-Models/blob/d7a3cc8e51d7c573771ae77a57f16b0662a905c6/2.0/CesiumMilkTruck/README.md) | `2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a` |
| `robot_amr.glb` | [amr.glb](https://github.com/MetaSonGi/automotive-factory-twin-world/tree/7377c6ddd11e7ea4c2f4b143d813111f03ff7b4f) | Factory Twin World contributors | MIT | [LICENSE](https://github.com/MetaSonGi/automotive-factory-twin-world/blob/7377c6ddd11e7ea4c2f4b143d813111f03ff7b4f/LICENSE) | `0bf5c1698aca2321afa800e0d071eb7a14b616f8a2ed8c8229a43e96396ecf4a` |
| `quadcopter_aerometric.glb` | [quadrotor-v3](https://github.com/JianghuiHu/aerometric/tree/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3) | AEROMETRIC contributors | CC0 1.0 | [LICENSE](https://github.com/JianghuiHu/aerometric/blob/2dcdd89f62521bdd333bba900a4428842e56aab0/public/models/quadrotor-v3/LICENSE) | `7f26120ec5294602da4669595434a9d933eb2426e023de01d1b65da02a7ae422` |

Only the truck embeds a texture, and its licence covers it. The upstream repositories say the AMR
was authored by script (`make-assets.py`) and the quadrotor was authored for its project, and neither
embeds an image.

## Attribution

"Cesium Milk Truck" by [Cesium](https://cesium.com), donated to the Khronos glTF Sample Models, is
licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The simulator scales and
rotates it, replaces the painted surface with numbered fleet colors and adds lights and trim. The original decal carries the Cesium name and logo, which are
trademarks covered by the
[Cesium trademark terms](https://github.com/AnalyticalGraphicsInc/cesium/wiki/CesiumTrademark.pdf).
The copyright licence does not grant trademark rights, so never present the truck as an endorsement.

"AMR" is copyright (c) 2026 Factory Twin World contributors and used under the MIT License linked
above.

## Generated geometry

The yard uses batched Godot primitives. [Paint](paint.gd) generates the surface maps,
contact shadows, numbers and signs without any external textures or fonts. The simulator
adds tires and hubs to the AMR, spins the quadrotor rotors and gives each model colored
bodywork, lights and an ID. The aerial map is a render of the empty procedural yard.
