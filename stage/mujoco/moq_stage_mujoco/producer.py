"""A state group begins on wake and at least once per second while watched."""

from __future__ import annotations

import asyncio
import logging
from datetime import timedelta
from math import dist, radians
from typing import Any

from .assets import CHUNK
from .control import Lease
from .geometry import Transform, rotation_angle
from .scene import Scene
from .wire import MAX_CAMERAS, MAX_ENTITIES, CameraPose, EntityPose, StateFrame, encode_state

MICRO = 1_000_000
# At 30 Hz (33,333 us/frame), firing one tick before 1 s keeps keyframes at least once per second.
KEYFRAME_INTERVAL_US = MICRO - 33_333
log = logging.getLogger(__name__)


def moved(a: Transform, b: Transform) -> bool:
    return (
        a.uniform_scale != b.uniform_scale
        or dist(a.pos, b.pos) > 0.0005
        or rotation_angle(a.quat, b.quat) > radians(0.05)
    )


class Stream:
    """Retain the last sent value, so sub-threshold motion accumulates."""

    def __init__(self) -> None:
        self.entities: dict[int, EntityPose] = {}
        self.cameras: dict[int, CameraPose] = {}
        self.start: int | None = None
        self.revision: int | None = None

    def _encode(self, frame: StateFrame) -> tuple[StateFrame, bytes]:
        if len(frame.entities) > MAX_ENTITIES:
            raise ValueError("entity count overflow")
        if len(frame.cameras) > MAX_CAMERAS:
            raise ValueError("camera count overflow")
        if frame.manifest_revision <= 0:
            raise ValueError("invalid revision")
        if sum(camera.director_active for camera in frame.cameras) > 1:
            raise ValueError("multiple directors")
        if len({entity.entity_id for entity in frame.entities}) != len(frame.entities):
            raise ValueError("duplicate entity id")
        if len({camera.camera_index for camera in frame.cameras}) != len(frame.cameras):
            raise ValueError("duplicate camera index")
        keyframe = (
            frame.keyframe
            or self.revision != frame.manifest_revision
            or self.start is None
            or frame.timestamp_us - self.start >= KEYFRAME_INTERVAL_US
        )
        if keyframe:
            entities = frame.entities
            cameras = frame.cameras
        else:
            entities = tuple(
                entity
                for entity in frame.entities
                if (old := self.entities.get(entity.entity_id)) is None
                or old.visible != entity.visible
                or moved(old.transform, entity.transform)
            )
            cameras = tuple(
                camera
                for camera in frame.cameras
                if (prev := self.cameras.get(camera.camera_index)) is None
                or moved(prev.transform, camera.transform)
                or camera.fov_deg != prev.fov_deg
                or camera.near != prev.near
                or camera.far != prev.far
                or camera.director_active != prev.director_active
            )
        out = StateFrame(frame.manifest_revision, frame.timestamp_us, entities, cameras, keyframe)
        data = encode_state(out)
        # Commit only after every record validates and encodes cleanly.
        if keyframe:
            self.start = frame.timestamp_us
            self.revision = frame.manifest_revision
            self.entities.clear()
            self.cameras.clear()
        for entity in entities:
            self.entities[entity.entity_id] = entity
        for camera in cameras:
            self.cameras[camera.camera_index] = camera
        return out, data

    def filter(self, frame: StateFrame) -> StateFrame:
        return self._encode(frame)[0]

    def encode(self, frame: StateFrame) -> bytes:
        return self._encode(frame)[1]


def publish_asset(track: Any, data: bytes) -> None:
    import moq  # type: ignore[import-not-found]

    group = track.append_group(data[:CHUNK], moq.Timestamp(0, MICRO))
    for offset in range(CHUNK, len(data), CHUNK):
        group.write_frame(data[offset : offset + CHUNK], moq.Timestamp(offset // CHUNK, MICRO))
    group.finish()


class Publisher:
    def __init__(self, broadcast: Any, scene: Scene, camera: Any | None = None) -> None:
        import moq  # type: ignore[import-not-found]

        self.scene = scene
        self.wake = asyncio.Event()
        self.leases = {"arm": Lease(), "rover": Lease()}
        self.catalog = moq.media.CatalogProducer(broadcast)
        self.stream = Stream()
        self.state = broadcast.publish_track("state", moq.TrackInfo(timescale=MICRO, max_age=timedelta(seconds=1)))
        self.state_demand = self.state.demand()
        self.group: Any = None
        info = moq.TrackInfo(timescale=MICRO, compression=moq.Compression.deflate())
        self.manifest = moq.json.SnapshotProducer(broadcast, broadcast.publish_track("manifest", info), deltas=False)
        self.status = moq.json.SnapshotProducer(broadcast, broadcast.publish_track("status", info), deltas=False)
        self.status_demand = self.status.demand()
        self.assets = []
        for name, data in scene.assets.tracks.items():
            track = broadcast.publish_track(name, moq.TrackInfo(timescale=MICRO, max_age=None))
            publish_asset(track, data)
            self.assets.append(track)
        self.wrist = None
        if camera is not None:
            from .video import Wrist

            self.wrist = Wrist(camera, scene.simulation.model)
        self.manifest.update(scene.manifest, self.catalog.now())
        self.window = 0.0
        self.count = 0
        self.rate = 0.0
        self.last_status = None
        self._last_state_us: int | None = None
        self._last_status_us: int | None = None

    def demands(self) -> tuple[Any, ...]:
        tracks = (self.state_demand, self.status_demand)
        return (*tracks, self.wrist.demand) if self.wrist else tracks

    def tick(self, now: float, *, watching: bool | None = None) -> None:
        import moq  # type: ignore[import-not-found]

        for lease in self.leases.values():
            lease.expire(now)
        if watching is None:
            watching = any(demand.wanted() for demand in self.demands())
        if watching:
            stamp = self.catalog.now()
            us = stamp.to_timedelta() // timedelta(microseconds=1)
            if self._last_state_us is not None:
                us = max(us, self._last_state_us + 1)
            timestamp = moq.Timestamp(us, MICRO)
            if self.group is None:
                log.info("waking stage")
                self.window, self.count = now, 0
            elif now - self.window >= 1.0:
                self.rate = round(self.count / (now - self.window), 1)
                self.window, self.count = now, 0
            self.count += 1
            data = self.stream.encode(self.scene.advance(self.leases, us, self.group is None))
            if data[1] & 1:
                if self.group is not None:
                    self.group.finish()
                self.group = self.state.append_group(data, timestamp)
            else:
                assert self.group is not None
                self.group.write_frame(data, timestamp)
            self._last_state_us = us
            if self.wrist:
                self.wrist.publish(self.scene.simulation, timestamp)
        elif self.group is not None:
            log.info("parking stage")
            self.group.finish()
            self.group = None
            self.rate = 0.0
            if self.wrist:
                self.wrist.next_tick = 0
        status = {
            "tickHz": self.rate,
            "demand": watching,
            "parked": not watching,
            "equivalentVideoKbps": 6000,
            "agents": {name: lease.status() for name, lease in self.leases.items()},
        }
        if status != self.last_status:
            status_us = self.catalog.now().to_timedelta() // timedelta(microseconds=1)
            if self._last_status_us is not None:
                status_us = max(status_us, self._last_status_us + 1)
            self.status.update(status, moq.Timestamp(status_us, MICRO))
            self._last_status_us = status_us
            self.last_status = status
