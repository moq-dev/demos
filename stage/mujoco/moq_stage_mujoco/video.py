"""Demand-driven software H.264 encoding for MuJoCo camera frames."""

from __future__ import annotations

import io
from dataclasses import dataclass


@dataclass(frozen=True)
class VideoConfig:
    width: int = 320
    height: int = 240
    fps: int = 15
    bitrate: int = 600_000


class H264Encoder:
    """Encode RGB frames as Annex-B H.264 with PyAV/libx264 on demand."""

    def __init__(self, config: VideoConfig = VideoConfig()) -> None:
        self.config = config
        try:
            import av  # type: ignore[import-not-found]
        except ImportError as error:
            raise RuntimeError("--camera-video requires the optional av package") from error
        self.av = av
        self.container = av.open(io.BytesIO(), mode="w", format="h264")
        self.stream = self.container.add_stream("libx264", rate=config.fps)
        self.stream.width = config.width
        self.stream.height = config.height
        self.stream.pix_fmt = "yuv420p"
        self.stream.bit_rate = config.bitrate
        self.stream.options = {"tune": "zerolatency", "preset": "ultrafast", "annexb": "1"}

    def encode(self, rgb: bytes) -> list[bytes]:
        expected = self.config.width * self.config.height * 3
        if len(rgb) != expected:
            raise ValueError(f"expected {expected} RGB bytes, got {len(rgb)}")
        frame = self.av.VideoFrame(self.config.width, self.config.height, "rgb24")
        frame.planes[0].update(rgb)
        return [bytes(packet) for packet in self.stream.encode(frame)]

    def flush(self) -> list[bytes]:
        return [bytes(packet) for packet in self.stream.encode(None)]

    def close(self) -> None:
        self.container.close()
