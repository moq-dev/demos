from math import isclose

import pytest

from moq_stage_mujoco.geometry import (
    Transform,
    camera_quat_zup_to_yup,
    normalize_quat,
    quat_conjugate,
    quat_multiply,
    quat_yup_to_zup,
    quat_zup_to_yup,
    yup_to_zup,
    zup_to_yup,
)


def test_position_round_trip() -> None:
    source = (1.25, -2.5, 3.75)
    assert yup_to_zup(zup_to_yup(source)) == source


def test_quaternion_round_trip() -> None:
    source = (0.2, -0.3, 0.4, 0.8)
    result = quat_yup_to_zup(quat_zup_to_yup(source))
    assert all(isclose(a, b, abs_tol=1e-12) for a, b in zip(Transform(quat=source).quat, result, strict=True))


def rotate(quat, vector):
    return quat_multiply(quat_multiply(quat, (*vector, 0.0)), quat_conjugate(quat))[:3]


@pytest.mark.parametrize("quat", [(0, 0, 0, 1), (0.2, -0.3, 0.4, 0.8), (0.5, 0.5, 0.5, 0.5)])
def test_camera_keeps_its_forward_and_up_directions(quat) -> None:
    source = normalize_quat(quat)
    result = camera_quat_zup_to_yup(source)
    for axis in ((0.0, 0.0, -1.0), (0.0, 1.0, 0.0)):
        assert rotate(result, axis) == pytest.approx(zup_to_yup(rotate(source, axis)), abs=1e-12)


def test_unrotated_mujoco_camera_looks_down() -> None:
    assert rotate(camera_quat_zup_to_yup((0, 0, 0, 1)), (0, 0, -1)) == pytest.approx((0, -1, 0))
