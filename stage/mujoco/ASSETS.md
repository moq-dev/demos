# MuJoCo Stage assets

The live producer creates all geometry at startup and publishes it as immutable
`assets/{sha256}` groups. The bytes are deterministic from `bay.xml` and the
MuJoCo 4.2 model, so a deployment can pin the digest printed in its manifest.
Every GLB is a self-contained glTF 2.0 binary with embedded buffers. The
procedural meshes are CC0 and contain separate articulated parts, wheels,
parcels, a monitor, and workcell geometry. Coarse and fine LODs differ in the
number of cylinder sides and omitted fine details.

| Asset family | Source | License | Runtime bytes |
| --- | --- | --- | --- |
| Workcell and robot GLBs | `moq_stage_mujoco/assets.py`, generated from the checked-in `bay.xml` | CC0 procedural geometry | 17 body assets, each with coarse and fine LODs |
| Bay coarse splat | `moq_stage_mujoco/assets.py::bay_spz(False)` | CC0 synthetic splat | 30,338 compressed bytes |
| Bay fine splat | `moq_stage_mujoco/assets.py::bay_spz(True)` | CC0 synthetic splat | 160,835 compressed bytes |

The SPZ files use the public SPZ v2 `NGSP` layout with degree-zero spherical
harmonics. The synthetic bay is a deterministic cutaway hangar with floor
lanes, workbench lighting, and a monitor wall. It has no downloaded textures or
third-party model bytes. `Assets.add` computes SHA-256 over the exact bytes and
keeps the digest in the manifest and track name.

For a production replacement, Google DeepMind's [MuJoCo Menagerie
Franka](https://github.com/google-deepmind/mujoco_menagerie/tree/main/franka_emika_panda)
model is Apache-2.0 and [Clearpath Jackal](https://github.com/google-deepmind/mujoco_menagerie/tree/main/clearpath_jackal)
is BSD-3-Clause. A deployment must export self-contained GLBs and record the
resulting checksum in the generated manifest. The shipped demo does not fetch
those repositories at runtime.
