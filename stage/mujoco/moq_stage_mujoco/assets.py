"""Bake local workcell meshes and the surrounding synthetic SPZ bay."""

from __future__ import annotations

import gzip
import hashlib
import json
import math
import struct
from typing import Any

from .geometry import Transform, Vec3, zup_to_yup

CHUNK = 65536


class Assets:
    def __init__(self) -> None:
        self.tracks: dict[str, bytes] = {}
        self.manifest: dict[str, Any] = {}

    def add(self, name: str, kind: str, coarse: bytes, fine: bytes) -> None:
        lods = {}
        for lod, data, limit in (("coarse", coarse, 4), ("fine", fine, 24)):
            if not 0 < len(data) <= (limit << 20) // (2 if kind == "spz" else 1):
                raise ValueError(f"{name} {lod} exceeds the asset size limit")
            digest = hashlib.sha256(data).hexdigest()
            track = f"assets/{digest}"
            self.tracks[track] = data
            lods[lod] = {"track": track, "sha256": digest, "bytes": len(data)}
        self.manifest[name] = {"kind": kind, "lods": lods}


def solid(size: Vec3, sides: int) -> tuple[list[Vec3], list[Vec3], list[tuple[float, float]]]:
    """Triangulate a box or cylinder along local Z, with flat normals and per-face UVs."""
    x, y, z = size
    if sides:
        ring = [(x * math.cos(math.tau * i / sides), x * math.sin(math.tau * i / sides)) for i in range(sides)]
        z = y
    else:
        ring = [(-x, -y), (x, -y), (x, y), (-x, y)]
    positions: list[Vec3] = []
    normals: list[Vec3] = []
    uv = []
    for a, b in zip(ring, ring[1:] + ring[:1], strict=True):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        positions.extend([(*a, -z), (*b, -z), (*b, z), (*a, -z), (*b, z), (*a, z)])
        normals.extend([(dy / length, -dx / length, 0)] * 6)
        uv.extend([(0, 1), (1, 1), (1, 0), (0, 1), (1, 0), (0, 0)])
        positions.extend([(0, 0, z), (*a, z), (*b, z), (0, 0, -z), (*b, -z), (*a, -z)])
        normals.extend([(0, 0, 1)] * 3 + [(0, 0, -1)] * 3)
        uv.extend([(0.5, 0.5)] * 6)
    return positions, normals, uv


def glb(model: Any, body: Any, *, fine: bool) -> bytes:
    """Export each body separately. State carries its world transform, including articulation."""
    blob = bytearray()
    views, accessors, materials, nodes, meshes = [], [], [], [], []

    def attribute(values: list, dims: int) -> int:
        start = len(blob)
        for row in values:
            blob.extend(struct.pack(f"<{dims}f", *row))
        views.append({"buffer": 0, "byteOffset": start, "byteLength": len(blob) - start})
        columns = list(zip(*struct.iter_unpack(f"<{dims}f", blob[start:]), strict=True))
        accessors.append(
            {
                "bufferView": len(views) - 1,
                "componentType": 5126,
                "count": len(values),
                "type": f"VEC{dims}",
                "min": list(map(min, columns)),
                "max": list(map(max, columns)),
            }
        )
        return len(accessors) - 1

    for i in range(int(body.geomnum[0])):
        geom = model.geom(int(body.geomadr[0]) + i)
        size = tuple(map(float, geom.size))
        # Only cylinders in bay.xml have a zero third dimension.
        cylinder = size[2] == 0
        if not fine and i and not cylinder and min(size) < 0.012:
            continue
        pos, normals, uv = solid((size[0], size[1], size[2]), (32 if fine else 8) if cylinder else 0)
        attrs = {
            "POSITION": attribute(list(map(zup_to_yup, pos)), 3),
            "NORMAL": attribute(list(map(zup_to_yup, normals)), 3),
        }
        if body.name == "screen":
            attrs["TEXCOORD_0"] = attribute(uv, 2)
        w, x, y, z = map(float, geom.quat)
        transform = Transform(tuple(geom.pos), (x, y, z, w)).to_yup()
        color = [round(float(v), 4) for v in geom.rgba]
        materials.append(
            {"pbrMetallicRoughness": {"baseColorFactor": color, "metallicFactor": 0.25, "roughnessFactor": 0.48}}
        )
        name = body.name if i == 0 else f"{body.name}-{i}"
        meshes.append({"name": name, "primitives": [{"attributes": attrs, "material": len(materials) - 1}]})
        nodes.append({"name": name, "mesh": len(meshes) - 1, "translation": transform.pos, "rotation": transform.quat})
    doc = {
        "asset": {"version": "2.0", "copyright": "CC0"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": materials,
        "buffers": [{"byteLength": len(blob)}],
        "bufferViews": views,
        "accessors": accessors,
    }
    raw = json.dumps(doc, separators=(",", ":")).encode()
    raw += b" " * (-len(raw) % 4)
    return (
        struct.pack("<4sII", b"glTF", 2, 28 + len(raw) + len(blob))
        + struct.pack("<I4s", len(raw), b"JSON")
        + raw
        + struct.pack("<I4s", len(blob), b"BIN\0")
        + blob
    )


def bay_spz(fine: bool) -> bytes:
    """Sample a cutaway hangar in Stage metres. SPZ v2, degree-zero SH, axis-aligned ellipsoids."""
    positions, colors, scales = bytearray(), bytearray(), bytearray()
    n = 192 if fine else 80
    pitch = 8 / n
    flat, wide = 0.009, pitch * 0.83
    amber, teal, light = (1.0, 0.56, 0.08), (0.03, 0.84, 0.74), (0.8, 0.95, 1.0)

    def splat(point: Vec3, rgb: Vec3, sigma: Vec3) -> None:
        for value in point:
            positions.extend(round(value * 4096).to_bytes(3, "little", signed=True))
        # The SPZ RGB field encodes DC coefficients with a 0.15 scale.
        colors.extend(round(255 * (0.5 + (value - 0.5) * 0.15 / 0.28209479)) for value in rgb)
        scales.extend(round(16 * (math.log(v) + 10)) for v in sigma)

    for i in range(n):
        x = (i + 0.5) * pitch - 4
        for j in range(n):
            z = (j + 0.5) * pitch - 4
            d = math.hypot(x, z)
            shade = 0.105 + 0.025 * ((i // (n // 8) + j // (n // 8)) % 2)
            color = (shade, shade + 0.05, shade + 0.09)
            if abs(d - 1.45) < pitch * 0.62:
                color = amber
            elif abs(d - 2.25) < pitch * 0.62 or (abs(d - 1.85) < pitch * 0.5 and int(math.atan2(x, z) * 10) % 2):
                color = teal
            splat((x, 0, z), color, (wide, flat, wide))
        for j in range(n // 2):
            h = (j + 0.5) * pitch
            edge = abs(x - round(x))
            color = (0.12, 0.2, 0.29) if edge > 0.07 else (0.06, 0.1, 0.16)
            if abs(h - 3.55) < pitch and edge > 0.13:
                color = light
            elif abs(h - 0.54) < pitch * 0.7:
                color = teal
            elif h < 0.25 and edge > 0.12:
                color = amber if (i + j) // 3 % 2 else (0.04, 0.06, 0.1)
            elif 1.4 < h < 2.75 and edge > 0.13:
                color = (0.14, 0.36, 0.46)
            splat((x, h, -3.5), color, (wide, wide, flat))
            splat((-3.55, h, x), color, (flat, wide, wide))
    count = len(positions) // 9
    header = struct.pack("<4sIIBBBB", b"NGSP", 2, count, 0, 12, 0, 0)
    # SPZ v2 stores XYZ of the unit quaternion in three unsigned bytes per splat.
    rotations = bytes((128, 128, 128)) * count
    return gzip.compress(header + positions + b"\xff" * count + colors + scales + rotations, mtime=0)
