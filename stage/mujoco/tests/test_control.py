import json

import pytest

from moq_stage_mujoco.control import AgentConfig, InvalidControl, LeaseManager, parse_control


def command(kind: str, sequence: int = 1, **extra: object) -> bytes:
    value = {"type": kind, "sequence": sequence, "timestamps": [{"label": "sent", "ts": 1000 + sequence}], **extra}
    return json.dumps(value).encode()


def test_exclusive_identity_and_workspace_clamp() -> None:
    manager = LeaseManager.from_configs([AgentConfig("arm", "ik_target", ((0, 0, -1), (2, 2, 1)))])
    accepted = parse_control(command("ik_target", x=3, y=1, z=-2, gripper=0.4))
    manager.accept("arm", "alice", "publisher-a", accepted, now=0)
    assert manager.agents["arm"].workspace_clamped
    with pytest.raises(InvalidControl):
        manager.accept("arm", "alice", "publisher-b", accepted, now=0.1)


def test_watchdog_and_idle_timeout() -> None:
    manager = LeaseManager.from_configs([AgentConfig("rover", "drive")])
    manager.accept("rover", "bob", "publisher", parse_control(command("drive", linear=0.2, angular=0)), now=0)
    assert manager.tick(now=1.01) == ["rover"]


def test_unknown_fields_rejected() -> None:
    value = json.loads(command("estop"))
    value["extra"] = True
    with pytest.raises(InvalidControl):
        parse_control(value)


def test_estop_heartbeat_and_reset_require_new_motion() -> None:
    manager = LeaseManager.from_configs([AgentConfig("rover", "drive")])
    manager.accept("rover", "bob", "publisher", parse_control(command("drive", linear=0.2, angular=0)), now=0)
    manager.accept("rover", "bob", "publisher", parse_control(command("estop", sequence=2)), now=0.1)
    manager.accept("rover", "bob", "publisher", parse_control(command("estop", sequence=3)), now=0.2)
    manager.accept("rover", "bob", "publisher", parse_control(command("reset_estop", sequence=4)), now=0.3)
    assert manager.agents["rover"].needs_motion
    with pytest.raises(InvalidControl):
        manager.accept("rover", "bob", "publisher", parse_control(command("reset_estop", sequence=5)), now=0.4)
