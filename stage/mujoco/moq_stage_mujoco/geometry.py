"""Coordinate and transform helpers for the Stage v1 Y-up wire format.

MuJoCo uses a right-handed Z-up frame.  Stage uses right-handed Y-up metres.
Keeping these operations in a small dependency-free module makes it possible
to test every conversion in the offline CI job.
"""

from __future__ import annotations

from dataclasses import dataclass
from math import acos, isfinite, sqrt
from typing import Iterable, TypeAlias

Vec3: TypeAlias = tuple[float, float, float]
Quat: TypeAlias = tuple[float, float, float, float]


def _finite(values: Iterable[float]) -> bool:
    return all(isfinite(float(value)) for value in values)


def normalize_quat(quat: Iterable[float]) -> Quat:
    values = tuple(float(value) for value in quat)
    if len(values) != 4 or not _finite(values):
        raise ValueError("quaternion must contain four finite values")
    # Stage encoders must agree to the last bit, and sum() compensates for rounding where they do not.
    x, y, z, w = values
    length = sqrt(x * x + y * y + z * z + w * w)
    if length == 0 or not isfinite(length):
        if not any(values):
            raise ValueError("quaternion must be non-zero")
        # Move even the smallest subnormal or largest finite value into squaring range.
        scale = 2.0 ** (768 if length == 0 else -768)
        return normalize_quat(v * scale for v in values)
    return tuple(value / length for value in values)  # type: ignore[return-value]


def quat_multiply(left: Quat, right: Quat) -> Quat:
    lx, ly, lz, lw = left
    rx, ry, rz, rw = right
    return (
        lw * rx + lx * rw + ly * rz - lz * ry,
        lw * ry - lx * rz + ly * rw + lz * rx,
        lw * rz + lx * ry - ly * rx + lz * rw,
        lw * rw - lx * rx - ly * ry - lz * rz,
    )


def quat_conjugate(quat: Quat) -> Quat:
    x, y, z, w = quat
    return (-x, -y, -z, w)


def _rotate_basis(quat: Quat, basis: Quat) -> Quat:
    """Change a rotation's basis by the fixed Z-up to Y-up rotation."""

    return normalize_quat(quat_multiply(quat_multiply(basis, quat), quat_conjugate(basis)))


# x stays x, MuJoCo +y becomes Stage -z, and MuJoCo +z becomes Stage +y.
# This is a -90 degree rotation about +x.
_ZUP_TO_YUP: Quat = (-sqrt(0.5), 0.0, 0.0, sqrt(0.5))


def zup_to_yup(position: Iterable[float]) -> Vec3:
    x, y, z = (float(value) for value in position)
    if not _finite((x, y, z)):
        raise ValueError("position must contain finite values")
    return (x, z, -y)


def yup_to_zup(position: Iterable[float]) -> Vec3:
    x, y, z = (float(value) for value in position)
    if not _finite((x, y, z)):
        raise ValueError("position must contain finite values")
    return (x, -z, y)


def quat_zup_to_yup(quat: Iterable[float]) -> Quat:
    return _rotate_basis(normalize_quat(quat), _ZUP_TO_YUP)


def quat_yup_to_zup(quat: Iterable[float]) -> Quat:
    return _rotate_basis(normalize_quat(quat), quat_conjugate(_ZUP_TO_YUP))


def camera_quat_zup_to_yup(quat: Iterable[float]) -> Quat:
    """Re-express a camera's world rotation in Stage axes.

    MuJoCo and Stage cameras both look along local -Z with +Y up, so only the
    world side changes basis. Conjugating, as for bodies whose meshes are also
    converted, would aim the camera along its own up vector.
    """

    return normalize_quat(quat_multiply(_ZUP_TO_YUP, normalize_quat(quat)))


def rotation_angle(left: Iterable[float], right: Iterable[float]) -> float:
    """Return the shortest angle in radians between two unit quaternions."""

    a = normalize_quat(left)
    b = normalize_quat(right)
    dot = min(1.0, abs(sum(x * y for x, y in zip(a, b, strict=True))))
    return 2.0 * acos(dot)


def clamp(value: float, low: float, high: float) -> float:
    return max(low, min(high, float(value)))


def clamp_vec(value: Iterable[float], minimum: Iterable[float], maximum: Iterable[float]) -> Vec3:
    vector = tuple(float(v) for v in value)
    low = tuple(float(v) for v in minimum)
    high = tuple(float(v) for v in maximum)
    if len(vector) != 3 or len(low) != 3 or len(high) != 3:
        raise ValueError("vectors must contain three values")
    if any(not isfinite(v) for v in (*vector, *low, *high)):
        raise ValueError("vectors must contain finite values")
    if any(a > b for a, b in zip(low, high, strict=True)):
        raise ValueError("bounds are not ordered")
    return tuple(clamp(v, a, b) for v, a, b in zip(vector, low, high, strict=True))  # type: ignore[return-value]


@dataclass(frozen=True)
class Transform:
    pos: Vec3 = (0.0, 0.0, 0.0)
    quat: Quat = (0.0, 0.0, 0.0, 1.0)
    uniform_scale: float = 1.0

    def __post_init__(self) -> None:
        object.__setattr__(self, "pos", tuple(float(v) for v in self.pos))
        object.__setattr__(self, "quat", normalize_quat(self.quat))
        if len(self.pos) != 3 or not _finite(self.pos):
            raise ValueError("transform position must be three finite values")
        if not isfinite(self.uniform_scale) or self.uniform_scale <= 0:
            raise ValueError("transform scale must be positive and finite")

    def to_yup(self) -> Transform:
        return Transform(zup_to_yup(self.pos), quat_zup_to_yup(self.quat), self.uniform_scale)

    def to_zup(self) -> Transform:
        return Transform(yup_to_zup(self.pos), quat_yup_to_zup(self.quat), self.uniform_scale)
