"""Demand parking independent of immutable assets."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class DemandParking:
    watched: set[str] = field(default_factory=set)
    parked: bool = True
    wake_generation: int = 0
    DEMAND_TRACKS = frozenset({"state", "status"})

    def set_watched(self, track: str, watched: bool) -> None:
        if watched:
            self.watched.add(track)
        else:
            self.watched.discard(track)
        was = self.parked
        self.parked = not bool(self.watched & self.DEMAND_TRACKS or any(self._camera_track(t) for t in self.watched))
        if was and not self.parked:
            self.wake_generation += 1

    @staticmethod
    def _camera_track(track: str) -> bool:
        return track.startswith("stage/") and "/cam/" in track and track.endswith(".hang")

    @property
    def demand(self) -> bool:
        return not self.parked

    def should_step(self) -> bool:
        return self.demand
