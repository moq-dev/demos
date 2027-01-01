"""Properties of this codec alone. `stage/web/differential.ts` compares it with the other two."""

import math

import pytest
from hypothesis import event, given
from hypothesis import strategies as st

from moq_stage_mujoco.geometry import Transform, normalize_quat, rotation_angle
from moq_stage_mujoco.producer import Stream
from moq_stage_mujoco.wire import MAX_CAMERAS, CameraPose, EntityPose, StateFrame, decode_state, encode_state

F32 = st.floats(width=32, allow_nan=False, allow_infinity=False)
POSITIVE = st.floats(min_value=2**-149, width=32, allow_nan=False, allow_infinity=False)
# MuJoCo computes in binary64, which reaches values that binary32 cannot hold.
F64 = st.floats(allow_nan=False, allow_infinity=False)


def transforms(number: st.SearchStrategy[float], scale: st.SearchStrategy[float]) -> st.SearchStrategy[Transform]:
    axis = st.floats(-1, 1)
    quat = st.tuples(axis, axis, axis, axis).filter(lambda q: math.hypot(*q) > 1e-6)
    return st.builds(Transform, st.tuples(number, number, number), quat, scale)


def frames(
    number: st.SearchStrategy[float], positive: st.SearchStrategy[float], ordered: bool = True
) -> st.SearchStrategy[StateFrame]:
    entity = st.builds(EntityPose, st.integers(0, 2**32 - 1), transforms(number, positive), st.booleans())
    clip = st.tuples(positive, positive)
    if ordered:
        clip = clip.map(sorted).filter(lambda pair: pair[0] < pair[1])
    camera = st.builds(
        lambda index, pose, fov, clip: CameraPose(index, pose, fov, *clip),
        st.integers(0, MAX_CAMERAS - 1),
        transforms(number, st.just(1.0)),
        st.floats(1, 179, width=32),
        clip,
    )
    return st.builds(
        StateFrame,
        st.integers(1, 2**32 - 1),
        st.integers(0, 2**64 - 1),
        st.lists(entity, max_size=6, unique_by=lambda e: e.entity_id).map(tuple),
        st.lists(camera, max_size=4, unique_by=lambda c: c.camera_index).map(tuple),
        st.booleans(),
    )


@given(frames(F32, POSITIVE))
def test_any_valid_frame_round_trips(frame: StateFrame) -> None:
    decoded = decode_state(encode_state(frame))
    assert (decoded.manifest_revision, decoded.timestamp_us) == (frame.manifest_revision, frame.timestamp_us)
    assert decoded.keyframe == frame.keyframe
    for sent, read in zip(frame.entities, decoded.entities, strict=True):
        assert (read.entity_id, read.visible) == (sent.entity_id, sent.visible)
        assert read.transform.uniform_scale == sent.transform.uniform_scale
    for sent, read in zip(frame.cameras, decoded.cameras, strict=True):
        assert (read.camera_index, read.director_active) == (sent.camera_index, sent.director_active)
        assert (read.fov_deg, read.near, read.far) == (sent.fov_deg, sent.near, sent.far)
    records = zip((*frame.entities, *frame.cameras), (*decoded.entities, *decoded.cameras), strict=True)
    for sent, read in records:
        assert read.transform.pos == sent.transform.pos
        assert read.transform.quat == pytest.approx(sent.transform.quat, abs=1.5 / 32767)


@given(frames(F64, F64.filter(lambda v: v > 0), ordered=False))
def test_any_binary64_frame_is_refused_or_readable(frame: StateFrame) -> None:
    """A scale can vanish and a clip range can close in binary32. A viewer must never see that."""
    try:
        data = encode_state(frame)
    except ValueError:
        event("refused")
        return
    event("encoded")
    assert len(decode_state(data).entities) == len(frame.entities)


@given(
    frames(F32, POSITIVE),
    st.lists(st.tuples(st.integers(0), st.integers(0, 255)), max_size=3),
    st.none() | st.integers(0),
    st.binary(max_size=3),
)
def test_hostile_bytes_raise_only_value_error(
    frame: StateFrame, edits: list[tuple[int, int]], cut: int | None, tail: bytes
) -> None:
    data = bytearray(encode_state(frame))
    for at, value in edits:
        data[at % len(data)] = value
    if cut is not None:
        del data[cut % len(data) :]
    data += tail
    try:
        decoded = decode_state(bytes(data))
    except ValueError:
        event("refused")
        return
    event("accepted")
    again = encode_state(decoded)
    assert len(again) == len(data)
    assert again[:20] == data[:20]


@given(st.binary(max_size=128))
def test_noise_raises_only_value_error(data: bytes) -> None:
    try:
        decode_state(data)
    except ValueError:
        pass


STEP = st.floats(-0.0004, 0.0004)


@given(st.lists(st.tuples(STEP, STEP, st.floats(-0.03, 0.03), st.booleans()), min_size=1, max_size=40))
def test_deltas_never_drift(steps: list[tuple[float, float, float, bool]]) -> None:
    """However small the steps, what a viewer holds stays within the send thresholds."""
    stream = Stream()
    x = z = degrees = 0.0
    held = Transform()
    for tick, (dx, dz, turn, flip) in enumerate(steps):
        x, z, degrees = x + dx, z + dz, degrees + turn
        half = math.radians(degrees / 2)
        sign = -1 if flip else 1
        pose = Transform((x, 0, z), normalize_quat((0, sign * math.sin(half), 0, sign * math.cos(half))))
        frame = stream.filter(StateFrame(1, tick, (EntityPose(7, pose),), (), tick == 0))
        for entity in decode_state(encode_state(frame)).entities:
            held = entity.transform
        # Allow what packing itself loses.
        assert math.dist(pose.pos, held.pos) <= 0.0005 + 1e-8
        assert math.degrees(rotation_angle(pose.quat, held.quat)) <= 0.05 + 0.006


@pytest.mark.parametrize("scale", [1e200, 1e-200, 2.0**-1074, float.fromhex("0x1.fffffffffffffp+1023")])
def test_extreme_quaternions(scale: float) -> None:
    pose = Transform(quat=(scale, -scale, scale, -scale))
    assert pose.quat == (0.5, -0.5, 0.5, -0.5)
    frame = StateFrame(1, 0, (EntityPose(1, pose),), (), True)
    assert decode_state(encode_state(frame)).entities[0].transform.quat == pose.quat
