"""Offline stage runtime and optional MoQ publication adapter."""

from __future__ import annotations

import asyncio
import logging
import time
from dataclasses import dataclass
from typing import Any, Callable

from .control import AgentConfig, ControlCommand, LeaseManager
from .demand import DemandParking
from .geometry import Transform
from .scene import Scene
from .wire import StateFrame, encode_state

log = logging.getLogger(__name__)


@dataclass
class RuntimeStats:
    tick_hz: float = 0.0
    equivalent_video_kbps: int = 0
    last_timestamp_us: int = 0


class StageRuntime:
    """Small deterministic kinematic fallback and demand-aware state source.

    When MuJoCo is installed, :meth:`with_mujoco` can be used by the CLI to
    replace the fallback stepper. The wire and lease behavior intentionally do
    not depend on the native simulator.
    """

    def __init__(self, scene: Scene, *, clock: Callable[[], float] = time.monotonic) -> None:
        self.scene = scene
        self.clock = clock
        self.demand = DemandParking()
        self.leases = LeaseManager.from_configs(
            [
                AgentConfig("arm", "ik_target", ((-1.2, 0.8, -1.0), (1.2, 2.6, 1.0)), (0.0, 1.2, 0.0)),
                AgentConfig("rover", "drive", None, (-2.0, 0.1, 2.0)),
            ]
        )
        self.rover = Transform((-2.0, 0.1, 2.0))
        self.arm = Transform((0.0, 1.2, 0.0))
        self.stats = RuntimeStats()
        self._last_tick: float | None = None
        self._last_keyframe = -1.0
        self._revision = scene.revision

    def set_watched(self, track: str, watched: bool) -> None:
        self.demand.set_watched(track, watched)

    def control(
        self,
        agent_id: str,
        pilot_id: str,
        publisher_identity: str,
        command: ControlCommand,
        *,
        now: float | None = None,
    ) -> bool:
        return self.leases.accept(
            agent_id, pilot_id, publisher_identity, command, now=self.clock() if now is None else now
        )

    def step(self, *, now: float | None = None) -> StateFrame | None:
        current = self.clock() if now is None else now
        self.leases.tick(now=current)
        if not self.demand.should_step():
            self.stats.tick_hz = 0.0
            return None
        if self._last_tick is None:
            delta = 1.0 / self.scene.target_hz
        else:
            delta = max(0.0, min(0.25, current - self._last_tick))
        self._last_tick = current
        rover_lease = self.leases.agents["rover"]
        if rover_lease.piloted and not rover_lease.estopped:
            # Stage +Z is forward for the fallback rover. Real MuJoCo uses the
            # same command values after the model's body-frame conversion.
            distance = rover_lease.linear * 1.5 * delta
            x, y, z = self.rover.pos
            self.rover = Transform((x, y, z - distance))
        arm_lease = self.leases.agents["arm"]
        if arm_lease.piloted and not arm_lease.estopped and arm_lease.target is not None:
            ratio = min(1.0, delta * 8.0)
            x, y, z = self.arm.pos
            tx, ty, tz = arm_lease.target
            self.arm = Transform((x + (tx - x) * ratio, y + (ty - y) * ratio, z + (tz - z) * ratio))
        elapsed = current - (self._last_keyframe if self._last_keyframe >= 0 else current)
        keyframe = self._last_keyframe < 0 or elapsed >= 1.0 or self.demand.wake_generation > 0
        if keyframe:
            self._last_keyframe = current
            self.demand.wake_generation = 0
        timestamp_us = int(current * 1_000_000)
        self.stats.last_timestamp_us = timestamp_us
        self.stats.tick_hz = self.scene.target_hz
        return self.scene.state(timestamp_us, keyframe=keyframe, rover=self.rover, arm=self.arm)

    def status(self) -> dict[str, Any]:
        return {
            "tickHz": round(self.stats.tick_hz, 2),
            "demand": self.demand.demand,
            "parked": self.demand.parked,
            "equivalentVideoKbps": self.stats.equivalent_video_kbps,
            "agents": self.leases.status(),
        }


class MoqStagePublisher:
    """Thin adapter around moq-rs, loaded only when the runtime is used."""

    def __init__(self, broadcast: Any, runtime: StageRuntime, assets: dict[str, bytes]) -> None:
        self.broadcast = broadcast
        self.runtime = runtime
        self.assets = assets
        self._tracks: dict[str, Any] = {}
        self._snapshot: Any = None
        self._status_snapshot: Any = None
        self._catalog: Any = None

    def open(self) -> None:
        import moq  # type: ignore[import-not-found]

        self._catalog = moq.media.CatalogProducer(self.broadcast)
        info = moq.TrackInfo(timescale=1_000_000, compression=moq.Compression.deflate())
        for name in ("manifest", "state", "status"):
            self._tracks[name] = self.broadcast.publish_track(name, info)
        self._snapshot = moq.json.SnapshotProducer(self.broadcast, self._tracks["manifest"])
        self._status_snapshot = moq.json.SnapshotProducer(self.broadcast, self._tracks["status"])
        # Immutable geometry is retained in one finished group and is written
        # before any state can reference it. Late subscribers can therefore
        # request only the LODs they do not already have.
        for digest, data in self.assets.items():
            track = self.broadcast.publish_track(f"assets/{digest}", moq.TrackInfo(timescale=1, max_age=None))
            self._tracks[f"assets/{digest}"] = track
            for offset in range(0, len(data), 65_536):
                track.write_frame(data[offset : offset + 65_536], self._catalog.now())

    def publish(self, frame: StateFrame | None) -> None:
        if frame is not None and "state" in self._tracks:
            self._tracks["state"].write_frame(encode_state(frame))
        if self._snapshot is not None and self.runtime.scene.manifest is not None:
            now = self._catalog.now()
            self._snapshot.update(self.runtime.scene.manifest, now)
            self._status_snapshot.update(self.runtime.status(), now)


async def run_for(runtime: StageRuntime, seconds: float) -> list[StateFrame]:
    """Run an offline deterministic loop, useful for relay smoke tests."""

    runtime.set_watched("state", True)
    frames: list[StateFrame] = []
    end = runtime.clock() + seconds
    while runtime.clock() < end:
        frame = runtime.step()
        if frame is not None:
            frames.append(frame)
        await asyncio.sleep(1 / runtime.scene.target_hz)
    return frames
