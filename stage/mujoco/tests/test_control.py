import json

from moq_stage_mujoco.control import Lease, Publication, parse_control


def command(kind="drive", sequence=1, **extra):
    value = {"type": kind, "sequence": sequence, "timestamps": [{"label": "sent", "ts": 1000 + sequence}], **extra}
    return json.dumps(value, separators=(",", ":")).encode()


def test_strict_parse_and_clamp():
    parsed = parse_control(command("ik_target", x=20, y=1, z=-20, gripper=2), "arm")
    assert parsed and parsed.clamped and parsed.motion.target is not None
    assert parse_control(command("drive", linear=2, angular=-2), "rover").motion.linear == 1
    assert parse_control(command("drive", linear=2, angular=0), "arm") is None


def test_identity_lease_watchdog_and_idle():
    lease = Lease()
    first = Publication("alice")
    second = Publication("alice")
    assert lease.accept(first, parse_control(command(linear=0.1, angular=0), "rover"), 0)
    assert not lease.accept(second, parse_control(command(sequence=2, linear=0.1, angular=0), "rover"), 0.1)
    lease.expire(1.2)
    assert lease.owner is None
    assert lease.accept(second, parse_control(command(sequence=3, linear=0.1, angular=0), "rover"), 1.3)
    lease.expire(31.4)
    assert lease.owner is None


def test_estop_reset_and_respawn():
    lease = Lease()
    p = Publication("bob")
    assert lease.accept(p, parse_control(command(linear=0.1, angular=0), "rover"), 0)
    assert lease.accept(p, parse_control(command("estop", 2), "rover"), 0.1)
    assert not lease.accept(p, parse_control(command(sequence=3, linear=0.1, angular=0), "rover"), 0.2)
    assert lease.accept(p, parse_control(command("reset_estop", 4), "rover"), 0.3)
    assert lease.motion is None
    assert lease.accept(p, parse_control(command(sequence=5, linear=0.2, angular=0), "rover"), 0.4)


def test_idle_reclaim_and_estop_lifetime():
    lease = Lease()
    p = Publication("ali")
    for i in range(120):
        assert lease.accept(p, parse_control(command("estop", i + 1), "arm"), i / 4)
    assert not lease.accept(p, parse_control(command("estop", 121), "arm"), 30)
    assert lease.status() == {"mode": "autonomous"} and not lease.stopped
    assert lease.accept(p, parse_control(command("reset_estop", 122), "arm"), 30.25)
    assert lease.accept(p, parse_control(command("estop", 123), "arm"), 30.5)
    assert lease.accept(p, parse_control(command("respawn", 124), "arm"), 30.75)
    assert not lease.stopped and not lease.motion
    assert lease.accept(p, parse_control(command("estop", 125), "arm"), 31)
    lease.close(Publication("ali"))
    assert lease.stopped
    lease.close(p)
    assert not lease.stopped and lease.owner is None


def test_golden_json_round_trip():
    from pathlib import Path

    fixtures = Path(__file__).parents[2] / "fixtures"
    inputs = json.loads((fixtures / "control.json").read_bytes())
    status = json.loads((fixtures / "status.json").read_bytes())
    for agent, pilot, commands in [("arm", "alice", inputs[:1]), ("rover", "bob", inputs[1:3])]:
        lease = Lease()
        owner = Publication(pilot)
        for i, record in enumerate(commands):
            parsed = parse_control(json.dumps(record).encode(), agent)
            assert parsed and lease.accept(owner, parsed, i / 4)
            assert not lease.accept(owner, parsed, i / 4)
        assert lease.status() == status["agents"][agent]


def test_bad_commands_do_not_escape():
    for payload in (
        command(linear=10**500, angular=0),
        command(linear=True, angular=0),
        command(linear=0, angular=0, extra=1),
        command("estop", timestamps=[]),
        command("estop", timestamps=[{"label": "sent", "ts": 0, "other": 0}]),
        command("estop", 2**53),
        command("estop", 0),
        command(linear=float("inf"), angular=0),
        b"\xff",
    ):
        assert parse_control(payload, "rover") is None
