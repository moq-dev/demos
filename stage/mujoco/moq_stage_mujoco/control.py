"""Strict anonymous teleoperation parsing and per-agent leases."""

from __future__ import annotations

import json
import math
from dataclasses import dataclass
from typing import Any, Literal

from .geometry import Vec3, clamp, clamp_vec

MAX_SAFE_INTEGER = 9_007_199_254_740_991
HEARTBEAT_WINDOW_S = 0.250
WATCHDOG_S = 1.0
IDLE_S = 30.0


@dataclass(frozen=True)
class AgentConfig:
    agent_id: str
    kind: Literal["ik_target", "drive"]
    bounds: tuple[Vec3, Vec3] | None = None
    initial_position: Vec3 = (0.0, 0.0, 0.0)


@dataclass(frozen=True)
class ControlCommand:
    type: Literal["ik_target", "drive", "estop", "reset_estop", "respawn"]
    sequence: int
    timestamps: tuple[dict[str, int], ...]
    x: float | None = None
    y: float | None = None
    z: float | None = None
    gripper: float | None = None
    linear: float | None = None
    angular: float | None = None


@dataclass
class AgentLease:
    config: AgentConfig
    pilot_id: str | None = None
    publisher_identity: str | None = None
    sequence: int | None = None
    timestamps: tuple[dict[str, int], ...] = ()
    last_seen: float = 0.0
    last_input: tuple[Any, ...] | None = None
    unchanged_since: float = 0.0
    estopped: bool = False
    needs_motion: bool = False
    workspace_clamped: bool = False
    target: Vec3 | None = None
    gripper: float = 0.0
    linear: float = 0.0
    angular: float = 0.0

    @property
    def piloted(self) -> bool:
        return self.pilot_id is not None

    def reset(self) -> None:
        self.pilot_id = None
        self.publisher_identity = None
        self.sequence = None
        self.timestamps = ()
        self.last_seen = 0.0
        self.last_input = None
        self.unchanged_since = 0.0
        self.estopped = False
        self.needs_motion = False
        self.workspace_clamped = False
        self.target = None
        self.gripper = 0.0
        self.linear = 0.0
        self.angular = 0.0


class InvalidControl(ValueError):
    """A malformed or unauthorized command that must not refresh a lease."""


def control_path(stage_name: str, agent_id: str, pilot_id: str) -> str:
    """Return the anonymous viewer publication path after segment validation."""

    if any(not segment or "/" in segment for segment in (stage_name, agent_id, pilot_id)):
        raise ValueError("stage, agent and pilot IDs must be single path segments")
    return f"viewer/stage/{stage_name}/{agent_id}/{pilot_id}"


def _number(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(float(value)):
        raise InvalidControl(f"{name} must be a finite number")
    return float(value)


def parse_control(payload: bytes | str | dict[str, Any]) -> ControlCommand:
    """Parse one complete JSON control frame and reject unknown fields."""

    if isinstance(payload, bytes):
        try:
            value = json.loads(payload.decode("utf-8"))
        except (UnicodeDecodeError, json.JSONDecodeError) as error:
            raise InvalidControl("control is not UTF-8 JSON") from error
    elif isinstance(payload, str):
        try:
            value = json.loads(payload)
        except json.JSONDecodeError as error:
            raise InvalidControl("control is not JSON") from error
    else:
        value = payload
    if not isinstance(value, dict):
        raise InvalidControl("control must be an object")
    kind = value.get("type")
    allowed: dict[str, set[str]] = {
        "ik_target": {"type", "sequence", "timestamps", "x", "y", "z", "gripper"},
        "drive": {"type", "sequence", "timestamps", "linear", "angular"},
        "estop": {"type", "sequence", "timestamps"},
        "reset_estop": {"type", "sequence", "timestamps"},
        "respawn": {"type", "sequence", "timestamps"},
    }
    if kind not in allowed:
        raise InvalidControl("unknown command type")
    if set(value) != allowed[kind]:
        raise InvalidControl("unexpected or missing command fields")
    sequence = value.get("sequence")
    if isinstance(sequence, bool) or not isinstance(sequence, int) or not 0 < sequence <= MAX_SAFE_INTEGER:
        raise InvalidControl("sequence must be a positive JSON-safe integer")
    timestamps = value.get("timestamps")
    if not isinstance(timestamps, list) or len(timestamps) != 1 or not isinstance(timestamps[0], dict):
        raise InvalidControl("exactly one timestamp is required")
    stamp = timestamps[0]
    if set(stamp) != {"label", "ts"} or stamp.get("label") != "sent":
        raise InvalidControl("timestamp label must be sent")
    ts = stamp.get("ts")
    if isinstance(ts, bool) or not isinstance(ts, int) or ts < 0 or ts > MAX_SAFE_INTEGER:
        raise InvalidControl("timestamp must be a non-negative JSON-safe integer")
    common = {"type": kind, "sequence": sequence, "timestamps": ({"label": "sent", "ts": ts},)}
    if kind == "ik_target":
        common.update(
            x=_number(value["x"], "x"),
            y=_number(value["y"], "y"),
            z=_number(value["z"], "z"),
            gripper=_number(value["gripper"], "gripper"),
        )
    elif kind == "drive":
        common.update(linear=_number(value["linear"], "linear"), angular=_number(value["angular"], "angular"))
    return ControlCommand(**common)  # type: ignore[arg-type]


@dataclass
class LeaseManager:
    """Arbitrate one exclusive publisher lease per controllable agent."""

    agents: dict[str, AgentLease]

    @classmethod
    def from_configs(cls, configs: list[AgentConfig]) -> LeaseManager:
        return cls({config.agent_id: AgentLease(config) for config in configs})

    def _lease(self, agent_id: str, pilot_id: str, identity: str, now: float) -> AgentLease:
        if not agent_id or "/" in agent_id or not pilot_id or "/" in pilot_id or not identity:
            raise InvalidControl("invalid lease identity")
        try:
            lease = self.agents[agent_id]
        except KeyError as error:
            raise InvalidControl("unknown agent") from error
        if lease.piloted and (lease.pilot_id != pilot_id or lease.publisher_identity != identity):
            raise InvalidControl("agent is leased by another publisher")
        if not lease.piloted:
            lease.pilot_id = pilot_id
            lease.publisher_identity = identity
            lease.last_seen = now
            lease.unchanged_since = now
        return lease

    def accept(self, agent_id: str, pilot_id: str, identity: str, command: ControlCommand, *, now: float) -> bool:
        lease = self._lease(agent_id, pilot_id, identity, now)
        if lease.sequence is not None and command.sequence <= lease.sequence:
            raise InvalidControl("stale or duplicate sequence")
        if command.type not in ({lease.config.kind} | {"estop", "reset_estop", "respawn"}):
            raise InvalidControl("command kind does not match agent")
        if lease.needs_motion and command.type not in {lease.config.kind, "estop"}:
            if not (command.type == "reset_estop" and lease.estopped):
                raise InvalidControl("fresh movement is required")
        previous_input = lease.last_input
        lease.sequence = command.sequence
        lease.timestamps = command.timestamps
        lease.last_seen = now
        if command.type == "ik_target":
            assert (
                command.x is not None
                and command.y is not None
                and command.z is not None
                and command.gripper is not None
            )
            if lease.config.bounds is None:
                target = (command.x, command.y, command.z)
            else:
                target = clamp_vec((command.x, command.y, command.z), *lease.config.bounds)
            lease.workspace_clamped = target != (command.x, command.y, command.z)
            lease.target = target
            lease.gripper = clamp(command.gripper, 0.0, 1.0)
            lease.last_input = (target, lease.gripper)
            lease.needs_motion = False
        elif command.type == "drive":
            assert command.linear is not None and command.angular is not None
            lease.linear = clamp(command.linear, -1.0, 1.0)
            lease.angular = clamp(command.angular, -1.0, 1.0)
            lease.last_input = (lease.linear, lease.angular)
            lease.workspace_clamped = False
            lease.needs_motion = False
        elif command.type == "estop":
            lease.estopped = True
            lease.needs_motion = True
            lease.last_input = ("estop",)
        elif command.type in {"reset_estop", "respawn"}:
            lease.estopped = False
            lease.needs_motion = True
            if command.type == "respawn":
                lease.target = lease.config.initial_position if lease.config.kind == "ik_target" else None
                lease.linear = lease.angular = 0.0
                lease.last_input = ("respawn",)
        if lease.last_input != previous_input:
            lease.unchanged_since = now
        return True

    def close(self, agent_id: str, identity: str) -> bool:
        lease = self.agents.get(agent_id)
        if lease is None or lease.publisher_identity != identity:
            return False
        lease.reset()
        return True

    def tick(self, *, now: float) -> list[str]:
        expired: list[str] = []
        for agent_id, lease in self.agents.items():
            if not lease.piloted:
                continue
            if now - lease.last_seen > WATCHDOG_S or now - lease.unchanged_since > IDLE_S:
                lease.reset()
                expired.append(agent_id)
        return expired

    def status(self) -> dict[str, dict[str, Any]]:
        result: dict[str, dict[str, Any]] = {}
        for agent_id, lease in self.agents.items():
            value: dict[str, Any] = {"mode": "piloted" if lease.piloted else "autonomous"}
            if lease.piloted:
                value.update(pilotId=lease.pilot_id, sequence=lease.sequence, timestamps=list(lease.timestamps))
                if lease.estopped:
                    value["estopped"] = True
                if lease.workspace_clamped:
                    value["workspaceClamped"] = True
            result[agent_id] = value
        return result
