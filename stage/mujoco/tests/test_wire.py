from pathlib import Path

import pytest

from moq_stage_mujoco.wire import decode_state, encode_state

FIXTURES = Path(__file__).parents[2] / "fixtures"


def test_fixture_frames_decode_and_round_trip() -> None:
    for name in ("state-keyframe.bin", "state-delta.bin"):
        frame = decode_state((FIXTURES / name).read_bytes())
        assert encode_state(frame) == (FIXTURES / name).read_bytes()


@pytest.mark.parametrize("name", ["state-overflow-entities.bin", "state-overflow-cameras.bin"])
def test_overflow_rejected(name: str) -> None:
    with pytest.raises(ValueError):
        decode_state((FIXTURES / name).read_bytes())
