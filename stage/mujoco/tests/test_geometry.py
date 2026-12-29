from math import isclose

from moq_stage_mujoco.geometry import Transform, quat_yup_to_zup, quat_zup_to_yup, yup_to_zup, zup_to_yup


def test_position_round_trip() -> None:
    source = (1.25, -2.5, 3.75)
    assert yup_to_zup(zup_to_yup(source)) == source


def test_quaternion_round_trip() -> None:
    source = (0.2, -0.3, 0.4, 0.8)
    result = quat_yup_to_zup(quat_zup_to_yup(source))
    assert all(isclose(a, b, abs_tol=1e-12) for a, b in zip(Transform(quat=source).quat, result, strict=True))


def test_identity_rotation_stays_identity_across_basis() -> None:
    assert quat_zup_to_yup((0, 0, 0, 1)) == (0, 0, 0, 1)
