"""Headless wrist camera. MuJoCo traces the rays, libx264 encodes the resulting RGB image."""

from __future__ import annotations

from fractions import Fraction
from math import radians, tan
from typing import Any

WIDTH, HEIGHT, FPS, BITRATE = 320, 240, 15, 600_000


class Wrist:
    def __init__(self, broadcast: Any, model: Any) -> None:
        import av  # type: ignore[import-not-found]
        import moq  # type: ignore[import-not-found]
        import numpy as np  # type: ignore[import-not-found]

        self.codec = av.CodecContext.create("libx264", "w")
        self.codec.width, self.codec.height = WIDTH, HEIGHT
        self.codec.time_base = Fraction(1, FPS)
        self.codec.pix_fmt = "yuv420p"
        self.codec.bit_rate = BITRATE
        self.codec.thread_count = 1
        self.codec.gop_size = FPS
        self.codec.flags |= av.codec.context.Flags.global_header
        self.codec.options = {"tune": "zerolatency", "preset": "ultrafast", "x264-params": "annexb=1:repeat-headers=1"}
        self.codec.open()
        init = moq.media.VideoInit(
            moq.media.VideoFormat.h264(),
            bytes(self.codec.extradata),
            hint=moq.media.VideoHint(
                coded=moq.media.Dimensions(width=WIDTH, height=HEIGHT), bitrate=BITRATE, framerate=float(FPS)
            ),
        )
        self.track = moq.media.TrackProducer.video(broadcast, init, target=moq.media.Named("main"))
        self.demand = self.track.demand()
        self.index = 0
        self.next_tick = 0
        focal = HEIGHT / (2 * tan(radians(model.camera("wrist").fovy[0]) / 2))
        y, x = np.indices((HEIGHT, WIDTH))
        rays = np.stack(
            (x + 0.5 - WIDTH / 2, HEIGHT / 2 - y - 0.5, np.full_like(x, -focal, dtype=float)), axis=-1
        ).reshape(-1, 3)
        self.rays = rays / np.linalg.norm(rays, axis=1, keepdims=True)
        self.ids = np.empty(WIDTH * HEIGHT, dtype=np.int32)
        self.dist = np.empty(WIDTH * HEIGHT)
        self.normals = np.zeros((WIDTH * HEIGHT, 3))
        self.palette = np.vstack((model.geom_rgba[:, :3], [0.1, 0.16, 0.22])) * 255

    def publish(self, simulation: Any, timestamp: Any) -> None:
        import av  # type: ignore[import-not-found]
        import numpy as np  # type: ignore[import-not-found]

        if not self.demand.wanted():
            self.next_tick = 0
            return
        if simulation.ticks < self.next_tick:
            return
        camera = simulation.data.camera("wrist")
        rays = self.rays @ camera.xmat.reshape(3, 3).T
        simulation.mujoco.mj_multiRay(
            simulation.model,
            simulation.data,
            camera.xpos,
            rays.ravel(),
            None,
            True,
            -1,
            self.ids,
            self.dist,
            self.normals.ravel(),
            WIDTH * HEIGHT,
            10.0,
        )
        intensity = 0.54 + 0.46 * np.clip(self.normals[:, 2] - 0.3 * self.normals[:, 0], 0, 1)
        rgb = (self.palette[self.ids] * intensity[:, None]).astype(np.uint8)
        frame = av.VideoFrame.from_ndarray(rgb.reshape(HEIGHT, WIDTH, 3), format="rgb24")
        frame.pts = self.index
        if not self.next_tick:
            frame.pict_type = av.video.frame.PictureType.I
        for packet in self.codec.encode(frame):
            self.track.write_frame(bytes(packet), timestamp)
        self.index += 1
        self.next_tick = simulation.ticks + 2
