"""One exclusive lease per robot. A Publication lives for one MoQ follow result."""

from __future__ import annotations

import json
import math
from dataclasses import dataclass
from typing import Any

from .geometry import Vec3, clamp, clamp_vec, yup_to_zup, zup_to_yup

# All points in this box have a non-singular elbow-up solution, clear of the pedestal and table.
WORKSPACE: tuple[Vec3, Vec3] = ((-0.23, -0.38, 0.833), (0.21, 0.38, 1.25))
KINDS = {"arm": "ik_target", "rover": "drive"}
AXES = {
    "ik_target": ("x", "y", "z", "gripper"),
    "drive": ("linear", "angular"),
    "estop": (),
    "reset_estop": (),
    "respawn": (),
}
WATCHDOG = 1
IDLE = 30


def bounds() -> dict[str, list[float]]:
    a, b = map(zup_to_yup, WORKSPACE)
    return {"min": [a[0], a[1], b[2]], "max": [b[0], b[1], a[2]]}


@dataclass(frozen=True)
class Input:
    kind: str
    target: Vec3 | None = None
    gripper: float = 0
    linear: float = 0
    angular: float = 0


@dataclass(frozen=True)
class Command:
    sequence: int
    sent: int
    motion: Input
    clamped: bool = False


def _integer(n: Any, minimum: int) -> bool:
    return type(n) in (int, float) and minimum <= n < 2**53 and int(n) == n


def _unique(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate key")
    return obj


def parse_control(payload: bytes, agent: str, *, workspace: tuple[Vec3, Vec3] | None = WORKSPACE) -> Command | None:
    # The five flat command shapes (including decimal binary64 coordinates) fit in 1 KiB.
    if len(payload) > 1024:
        return None
    try:
        obj = json.loads(payload.decode("utf8"), object_pairs_hook=_unique)
        if not isinstance(obj, dict):
            return None
        kind = obj["type"]
        axes = AXES[kind]
        if set(obj) != {"type", "sequence", "timestamps", *axes} or (axes and kind != KINDS[agent]):
            return None
        stamps = obj["timestamps"]
        if not isinstance(stamps, list) or len(stamps) != 1 or not isinstance(stamps[0], dict):
            return None
        stamp = stamps[0]
        if set(stamp) != {"label", "ts"} or stamp["label"] != "sent":
            return None
        seq, sent = obj["sequence"], stamp["ts"]
        if not _integer(seq, 1) or not _integer(sent, 0):
            return None
        seq, sent = int(seq), int(sent)
        if any(type(obj[k]) not in (int, float) or not math.isfinite(obj[k]) for k in axes):
            return None
        if kind == "ik_target":
            point = yup_to_zup((obj["x"], obj["y"], obj["z"]))
            safe = clamp_vec(point, *workspace) if workspace else point
            return Command(seq, sent, Input(kind, safe, clamp(obj["gripper"], 0, 1)), safe != point)
        if kind == "drive":
            return Command(
                seq, sent, Input(kind, linear=clamp(obj["linear"], -1, 1), angular=clamp(obj["angular"], -1, 1))
            )
        return Command(seq, sent, Input(kind))
    except (ValueError, KeyError, TypeError, OverflowError, RecursionError):
        return None


@dataclass(eq=False)
class Publication:
    # Object identity distinguishes even successive publishers of the same pilot path.
    pilot: str
    sequence: int = 0
    idle_inputs: tuple[Input, ...] = ()


@dataclass
class Lease:
    owner: Publication | None = None
    last: Command | None = None
    seen: float = 0
    changed: float = 0
    stopped: bool = False
    ignored: Input | None = None

    def close(self, publication: Publication) -> None:
        publication.idle_inputs = ()
        if self.owner is publication:
            self.owner = None
            self.last = None
            self.stopped = False
            self.ignored = None

    @property
    def deadline(self) -> float:
        return min(self.changed + IDLE, self.seen + WATCHDOG)

    def expire(self, now: float) -> None:
        if self.owner and self.last:
            if now - self.changed >= IDLE:
                owner, motion, ignored = self.owner, self.last.motion, self.ignored
                self.close(owner)
                owner.idle_inputs = (motion, ignored) if ignored else (motion,)
            elif now - self.seen >= WATCHDOG:
                self.close(self.owner)

    def accept(self, publication: Publication, cmd: Command, now: float) -> bool:
        self.expire(now)
        if cmd.sequence <= publication.sequence:
            return False
        publication.sequence = cmd.sequence
        if self.owner is not None and self.owner is not publication:
            return False
        if self.stopped and cmd.motion.kind in ("drive", "ik_target"):
            # Feed the watchdog without applying motion or extending the idle deadline.
            self.seen = now
            self.ignored = cmd.motion
            return False
        if cmd.motion in publication.idle_inputs:
            return False
        publication.idle_inputs = ()
        if cmd.motion.kind != "estop":
            self.ignored = None
        if not self.last or cmd.motion != self.last.motion:
            self.changed = now
        self.owner, self.last, self.seen = publication, cmd, now
        if cmd.motion.kind == "estop":
            self.stopped = True
        elif cmd.motion.kind in ("reset_estop", "respawn"):
            self.stopped = False
        return True

    @property
    def motion(self) -> Input | None:
        if not self.last or self.stopped or self.last.motion.kind in ("reset_estop", "respawn"):
            return None
        return self.last.motion

    def status(self) -> dict[str, Any]:
        if not self.owner or not self.last:
            return {"mode": "autonomous"}
        result: dict[str, Any] = {
            "mode": "piloted",
            "pilotId": self.owner.pilot,
            "sequence": self.last.sequence,
            "timestamps": [{"label": "sent", "ts": self.last.sent}],
        }
        if self.stopped:
            result["estopped"] = True
        if self.last.clamped:
            result["workspaceClamped"] = True
        return result
