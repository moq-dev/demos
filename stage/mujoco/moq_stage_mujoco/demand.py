"""Demand parking independent of manifest and asset retention."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class DemandParking:
    """Track subscriptions that keep physics and state ticks alive."""

    watched: set[str] = field(default_factory=set)
    parked: bool = True
    wake_generation: int = 0

    DEMAND_TRACKS = frozenset({"state", "status"})

    def set_watched(self, track: str, watched: bool) -> None:
        if watched:
            self.watched.add(track)
        else:
            self.watched.discard(track)
        was_parked = self.parked
        self.parked = not bool(
            self.watched & self.DEMAND_TRACKS or any(self._camera_track(track) for track in self.watched)
        )
        if was_parked and not self.parked:
            self.wake_generation += 1

    @staticmethod
    def _camera_track(track: str) -> bool:
        return track.startswith("stage/") and track.endswith(".hang") and "/cam/" in track

    @property
    def demand(self) -> bool:
        return not self.parked

    def should_step(self) -> bool:
        return self.demand
