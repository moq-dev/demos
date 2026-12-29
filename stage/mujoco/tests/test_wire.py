import json
from dataclasses import replace
from pathlib import Path

import pytest

from moq_stage_mujoco.geometry import Transform
from moq_stage_mujoco.wire import CameraPose, StateFrame, decode_state, encode_state

FIXTURES = Path(__file__).parents[2] / "fixtures"
VECTORS = json.loads((FIXTURES / "state-vectors.json").read_text())
MANIFEST = json.loads((FIXTURES / "manifest.json").read_text())


@pytest.mark.parametrize("name", ["keyframe", "delta"])
def test_fixture_frames_decode_and_round_trip(name: str) -> None:
    vector = VECTORS[name]
    data = (FIXTURES / vector["file"]).read_bytes()
    frame = decode_state(data, MANIFEST)
    header = vector["header"]
    assert (frame.manifest_revision, frame.timestamp_us) == (header["manifestRevision"], header["timestampUs"])
    assert frame.keyframe == bool(header["flags"])
    assert len(frame.entities) == len(vector["entities"])
    assert len(frame.cameras) == len(vector["cameras"])
    for entity, row in zip(frame.entities, vector["entities"], strict=True):
        assert (entity.entity_id, int(entity.visible)) == (row["entityId"], row["flags"])
        assert entity.transform.uniform_scale == row["uniformScale"]
        assert list(entity.transform.pos) == row["pos"]
        assert entity.transform.quat == pytest.approx(row["quat"], abs=1e-12)
    for camera, row in zip(frame.cameras, vector["cameras"], strict=True):
        assert (camera.camera_index, int(camera.director_active)) == (row["cameraIndex"], row["flags"])
        assert (camera.fov_deg, camera.near, camera.far) == (row["fovDeg"], row["near"], row["far"])
        assert list(camera.transform.pos) == row["pos"]
        assert camera.transform.quat == pytest.approx(row["quat"], abs=1e-12)
    assert encode_state(frame) == data


@pytest.mark.parametrize("row", [pytest.param(r, id=f"{i}-{r['reason']}") for i, r in enumerate(VECTORS["invalid"])])
def test_hostile_vector_rejected(row: dict[str, str]) -> None:
    data = (FIXTURES / row["file"]).read_bytes() if "file" in row else bytes.fromhex(row["hex"])
    with pytest.raises(ValueError):
        decode_state(data, MANIFEST)


def test_multiple_directors_rejected() -> None:
    cameras = tuple(CameraPose(i, Transform((0, 0, 0), (0, 0, 0, 1)), 60, 0.1, 10, True) for i in range(2))
    with pytest.raises(ValueError, match="multiple directors"):
        encode_state(StateFrame(1, 0, (), cameras, True))
    data = bytearray(encode_state(StateFrame(1, 0, (), (cameras[0], replace(cameras[1], director_active=False)), True)))
    data[20 + 36 + 2] = 1
    with pytest.raises(ValueError, match="multiple directors"):
        decode_state(data)
