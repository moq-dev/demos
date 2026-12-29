"""Encoding and validation for Stage v1 binary state frames."""

from __future__ import annotations

import math
import struct
from dataclasses import dataclass
from typing import Any, Iterable, Mapping

from .geometry import Quat, Transform, normalize_quat

HEADER = struct.Struct("<BBHIQHH")
ENTITY = struct.Struct("<I3f4hfI")
CAMERA = struct.Struct("<HH3f4hfff")
MAX_ENTITIES = 4096
MAX_CAMERAS = 64


@dataclass(frozen=True)
class EntityPose:
    entity_id: int
    transform: Transform
    visible: bool = True


@dataclass(frozen=True)
class CameraPose:
    camera_index: int
    transform: Transform
    fov_deg: float
    near: float
    far: float
    director_active: bool = False


@dataclass(frozen=True)
class StateFrame:
    manifest_revision: int
    timestamp_us: int
    entities: tuple[EntityPose, ...]
    cameras: tuple[CameraPose, ...]
    keyframe: bool = False


def _round_away(value: float) -> int:
    return math.floor(value + 0.5) if value >= 0 else math.ceil(value - 0.5)


def encode_quat(quat: Iterable[float]) -> tuple[int, int, int, int]:
    normalized = normalize_quat(quat)
    values = tuple(_round_away(value * 32767.0) for value in normalized)
    return values  # type: ignore[return-value]


def decode_quat(values: Iterable[int]) -> Quat:
    packed = tuple(int(value) for value in values)
    if len(packed) != 4 or any(value == -32768 or value < -32767 or value > 32767 for value in packed):
        raise ValueError("invalid packed quaternion")
    return normalize_quat(value / 32767.0 for value in packed)


def _finite(values: Iterable[float]) -> bool:
    return all(math.isfinite(float(value)) for value in values)


def encode_state(frame: StateFrame) -> bytes:
    entities = tuple(frame.entities)
    cameras = tuple(frame.cameras)
    if len(entities) > MAX_ENTITIES or len(cameras) > MAX_CAMERAS:
        raise ValueError("state record count overflow")
    if frame.manifest_revision < 1 or frame.manifest_revision > 0xFFFFFFFF:
        raise ValueError("manifest revision out of range")
    if frame.timestamp_us < 0 or frame.timestamp_us > 0xFFFFFFFFFFFFFFFF:
        raise ValueError("timestamp out of range")
    if sum(camera.director_active for camera in cameras) > 1:
        raise ValueError("multiple directors")
    out = bytearray(
        HEADER.pack(
            1, 1 if frame.keyframe else 0, 0, frame.manifest_revision, frame.timestamp_us, len(entities), len(cameras)
        )
    )
    entity_ids: set[int] = set()
    for record in entities:
        if record.entity_id in entity_ids or record.entity_id < 0 or record.entity_id > 0xFFFFFFFF:
            raise ValueError("duplicate or invalid entity id")
        entity_ids.add(record.entity_id)
        if not _finite((*record.transform.pos, record.transform.uniform_scale)) or record.transform.uniform_scale <= 0:
            raise ValueError("invalid entity transform")
        out.extend(
            ENTITY.pack(
                record.entity_id,
                *record.transform.pos,
                *encode_quat(record.transform.quat),
                record.transform.uniform_scale,
                int(record.visible),
            )
        )
    camera_indices: set[int] = set()
    for record in cameras:
        if record.camera_index in camera_indices or record.camera_index < 0 or record.camera_index > 0xFFFF:
            raise ValueError("duplicate or invalid camera index")
        camera_indices.add(record.camera_index)
        if not _finite(
            (*record.transform.pos, record.transform.uniform_scale, record.fov_deg, record.near, record.far)
        ):
            raise ValueError("invalid camera values")
        if not 0 < record.fov_deg < 180 or not 0 < record.near < record.far:
            raise ValueError("invalid camera projection")
        out.extend(
            CAMERA.pack(
                record.camera_index,
                int(record.director_active),
                *record.transform.pos,
                *encode_quat(record.transform.quat),
                record.fov_deg,
                record.near,
                record.far,
            )
        )
    return bytes(out)


def decode_state(data: bytes, manifest: Mapping[str, Any] | None = None) -> StateFrame:
    """Decode one complete frame. A manifest also bounds its entity IDs and camera indices."""
    if len(data) < HEADER.size:
        raise ValueError("truncated")
    version, frame_flags, reserved, revision, timestamp, entity_count, camera_count = HEADER.unpack_from(data)
    if version != 1:
        raise ValueError("bad version")
    if frame_flags & ~1 or reserved:
        raise ValueError("invalid flags or reserved bits")
    if revision == 0:
        raise ValueError("invalid revision")
    if entity_count > MAX_ENTITIES:
        raise ValueError("entity count overflow")
    if camera_count > MAX_CAMERAS:
        raise ValueError("camera count overflow")
    expected_length = HEADER.size + ENTITY.size * entity_count + CAMERA.size * camera_count
    if len(data) < expected_length:
        raise ValueError("truncated record")
    if len(data) > expected_length:
        raise ValueError("trailing bytes")
    known = None if manifest is None else {entity["id"] for entity in manifest["entities"]}
    camera_limit = MAX_CAMERAS if manifest is None else len(manifest["cameras"])
    entities: list[EntityPose] = []
    offset = HEADER.size
    ids: set[int] = set()
    for _ in range(entity_count):
        values = ENTITY.unpack_from(data, offset)
        offset += ENTITY.size
        entity_id, x, y, z, qx, qy, qz, qw, scale, visible = values
        if known is not None and entity_id not in known:
            raise ValueError("unknown entity")
        if entity_id in ids or visible & ~1 or not _finite((x, y, z, scale)) or scale <= 0:
            raise ValueError("invalid entity record")
        ids.add(entity_id)
        entities.append(
            EntityPose(entity_id, Transform((x, y, z), decode_quat((qx, qy, qz, qw)), scale), bool(visible))
        )
    cameras: list[CameraPose] = []
    indices: set[int] = set()
    for _ in range(camera_count):
        values = CAMERA.unpack_from(data, offset)
        offset += CAMERA.size
        index, flags, x, y, z, qx, qy, qz, qw, fov, near, far = values
        if index >= camera_limit or index in indices or flags & ~1:
            raise ValueError("invalid camera record")
        if not _finite((x, y, z, fov, near, far)) or not 0 < fov < 180 or not 0 < near < far:
            raise ValueError("invalid camera values")
        indices.add(index)
        cameras.append(
            CameraPose(index, Transform((x, y, z), decode_quat((qx, qy, qz, qw))), fov, near, far, bool(flags))
        )
    if sum(camera.director_active for camera in cameras) > 1:
        raise ValueError("multiple directors")
    return StateFrame(revision, timestamp, tuple(entities), tuple(cameras), bool(frame_flags & 1))
