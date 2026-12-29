"""Content-addressed, bounded asset transfer helpers."""

from __future__ import annotations

import hashlib
from dataclasses import dataclass
from pathlib import Path
from typing import Iterator

MAX_FRAME_BYTES = 65_536
MAX_COARSE_BYTES = 4 * 1024 * 1024
MAX_FINE_BYTES = 24 * 1024 * 1024


@dataclass(frozen=True)
class Asset:
    path: Path
    kind: str
    lod: str
    data: bytes
    sha256: str

    @property
    def track(self) -> str:
        return f"assets/{self.sha256}"

    @property
    def bytes(self) -> int:
        return len(self.data)

    def chunks(self, size: int = MAX_FRAME_BYTES) -> Iterator[bytes]:
        if not 1 <= size <= MAX_FRAME_BYTES:
            raise ValueError("asset chunk size must be 1..65536")
        for offset in range(0, len(self.data), size):
            yield self.data[offset : offset + size]


def load_asset(path: str | Path, *, kind: str | None = None, lod: str | None = None) -> Asset:
    source = Path(path)
    data = source.read_bytes()
    suffix = source.suffix.lower().lstrip(".")
    resolved_kind = kind or suffix
    if resolved_kind not in {"glb", "spz"}:
        raise ValueError("asset kind must be glb or spz")
    resolved_lod = lod or ("coarse" if "coarse" in source.stem else "fine")
    if resolved_lod not in {"coarse", "fine"}:
        raise ValueError("asset LOD must be coarse or fine")
    limit = MAX_COARSE_BYTES if resolved_lod == "coarse" else MAX_FINE_BYTES
    if not 0 < len(data) <= limit:
        raise ValueError(f"{resolved_lod} asset exceeds its size limit")
    return Asset(source, resolved_kind, resolved_lod, data, hashlib.sha256(data).hexdigest())


def verify_asset_chunks(asset: Asset, chunks: list[bytes] | tuple[bytes, ...]) -> bytes:
    """Join a finished group and verify its exact content-addressed digest."""

    if not chunks or any(not chunk or len(chunk) > MAX_FRAME_BYTES for chunk in chunks):
        raise ValueError("invalid asset chunks")
    data = b"".join(chunks)
    if len(data) != asset.bytes:
        raise ValueError("asset length mismatch")
    if hashlib.sha256(data).hexdigest() != asset.sha256:
        raise ValueError("asset digest mismatch")
    return data
