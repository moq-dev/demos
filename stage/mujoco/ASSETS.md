# MuJoCo stage assets

The producer keeps geometry content-addressed. Deployments may replace the
development meshes below with files fetched from the listed upstream sources,
provided the SHA-256 recorded in the manifest is recomputed from the exact
bytes.

| Asset | Source and author | License | SHA-256 of the shipped development bytes | Runtime use |
| --- | --- | --- | --- | --- |
| Arm GLB proxy, coarse | [Stage fixture](../../stage/fixtures/coarse.glb), MoQ demos contributors | CC0 synthetic geometry | `38fdbc8cea476b931882f41212d1a78b9c30ee8a776af1f3e206440207028e61` | articulated arm coarse LOD |
| Arm GLB proxy, fine | [Stage fixture](../../stage/fixtures/fine.glb), MoQ demos contributors | CC0 synthetic geometry | `9352a3fc6659bc96efeb0b5e38b1fb7f8a344711a6dfc9e330e19fe4afe0d518` | articulated arm fine LOD |
| Rover GLB proxy | same CC0 fixture bytes as the arm proxy | CC0 synthetic geometry | see GLB rows above | wheeled rover LODs |
| Bay splat, coarse | [Stage fixture](../../stage/fixtures/coarse.spz), MoQ demos contributors | CC0 synthetic splat | `d5e0d4a6e5d4eea1b79ce779ea8286860350bf555abad2ccc10adc09777a82f6` | coarse SPZ environment |
| Bay splat, fine | [Stage fixture](../../stage/fixtures/fine.spz), MoQ demos contributors | CC0 synthetic splat | `5a7760904f69b4dabb63e99978e2c053039722e17019af36cb0cd3f5d04c94ee` | fine SPZ environment |

Deployments can replace the proxy meshes with the openly licensed [Franka
Panda](https://github.com/google-deepmind/mujoco_menagerie/tree/main/franka_emika_panda)
model from Google DeepMind under Apache-2.0 or the [Clearpath
Jackal](https://github.com/google-deepmind/mujoco_menagerie/tree/main/clearpath_jackal)
model under BSD-3-Clause. Those replacements are fetched and hashed by the
deployment, so their exact digest belongs in that deployment's manifest.

Generated files are intentionally not committed. `load_asset` enforces the
4 MiB coarse and 24 MiB fine limits and calculates the SHA-256 used in
`assets/{sha256}` tracks. Keep the source URL and resulting digest alongside a
deployment manifest when shipping fetched binaries.
