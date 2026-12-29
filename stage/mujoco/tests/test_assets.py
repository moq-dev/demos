import gzip
import hashlib
import json
import struct
from types import SimpleNamespace

from moq_stage_mujoco.assets import Assets, bay_spz, glb


def test_complete_spz_v2_lods():
    assets = Assets()
    assets.add("bay", "spz", bay_spz(False), bay_spz(True))
    for lod, count in (("coarse", 12800), ("fine", 73728)):
        ref = assets.manifest["bay"]["lods"][lod]
        raw = assets.tracks[ref["track"]]
        assert len(raw) == ref["bytes"]
        assert hashlib.sha256(raw).hexdigest() == ref["sha256"]
        spz = gzip.decompress(raw)
        assert struct.unpack_from("<4sIIBBBB", spz) == (b"NGSP", 2, count, 0, 12, 0, 0)
        # SPZ v2 includes three bytes per quaternion, even for identity rotations.
        assert len(spz) == 16 + (9 + 1 + 3 + 3 + 3) * count
        assert spz[-3 * count :] == bytes([128]) * (3 * count)


def test_embedded_mesh_uv_and_basis():
    geom = SimpleNamespace(pos=(1, 2, 3), size=(0.8, 0.01, 0.6), quat=(1, 0, 0, 0), rgba=(0.5, 0.6, 0.7, 1))
    model = SimpleNamespace(geom=lambda i: geom)
    body = SimpleNamespace(name="screen", geomnum=[1], geomadr=[0])
    data = glb(model, body, fine=True)
    assert struct.unpack_from("<4sII", data) == (b"glTF", 2, len(data))
    length, tag = struct.unpack_from("<I4s", data, 12)
    doc = json.loads(data[20 : 20 + length])
    assert tag == b"JSON" and doc["nodes"][0]["translation"] == [1, 3, -2]
    assert doc["meshes"][0]["name"] == "screen"
    assert "TEXCOORD_0" in doc["meshes"][0]["primitives"][0]["attributes"]
    assert doc["buffers"] == [{"byteLength": len(data) - length - 28}]
