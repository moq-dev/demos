"""Drive the lease with random call sequences, checking its safety invariants after each one.

The seed is fixed so CI is deterministic. Stress with FUZZ_CASES and FUZZ_SEED.
"""

import os
import random

from moq_stage_mujoco.control import IDLE, WATCHDOG, Command, Input, Lease, Publication

CASES = int(os.environ.get("FUZZ_CASES", 300))
SEED = int(os.environ.get("FUZZ_SEED", 1))
HEARTBEAT = 0.25
MOTIONS = [Input("drive", linear=0.5), Input("drive", linear=1.0)]
INPUTS = [*MOTIONS, *MOTIONS, Input("estop"), Input("reset_estop"), Input("respawn")]


def check(lease):
    if lease.owner is None:
        assert lease.motion is None and not lease.stopped, "motion or a stop outlived its lease"
        assert lease.status() == {"mode": "autonomous"}
    if lease.stopped:
        assert lease.motion is None or lease.motion.kind == "estop", "motion while stopped"


def expire(lease, idle, seen, changed, now):
    """Expire, and check it happened exactly on the reference deadlines."""
    owner, last = lease.owner, lease.last
    last_ignored = lease.ignored
    lease.expire(now)
    if owner is not None:
        timed_out = now - changed >= IDLE
        assert (lease.owner is None) == (timed_out or now - seen >= WATCHDOG)
        if timed_out:
            idle[owner] = (last.motion, last_ignored)
    else:
        assert lease.owner is None
    check(lease)


def test_random_sequences_keep_the_lease_exclusive():
    rng = random.Random(SEED)
    outcomes = {"spoofed": 0, "idled": 0, "expired": 0, "closed": 0}
    for _ in range(CASES):
        lease = Lease()
        # The same pilot under two publications, twice.
        publications = [Publication(pilot) for pilot in ("ann", "ann", "bob", "bob")]
        idle = {}
        now, sequence, seen, changed = 0.0, 0, 0.0, 0.0
        for _ in range(rng.randrange(1, 40)):
            who = rng.choice(publications)
            op = rng.random()
            if op < 0.2:
                now += rng.choice([WATCHDOG - 0.125, WATCHDOG, IDLE, rng.random() * 1.5])
                held = lease.owner is not None
                expire(lease, idle, seen, changed, now)
                outcomes["expired"] += held and lease.owner is None
            elif op < 0.3:
                before = (lease.owner, lease.stopped, lease.last)
                lease.close(who)
                idle.pop(who, None)
                if before[0] is who:
                    assert lease.owner is None
                    outcomes["closed"] += 1
                else:
                    assert (lease.owner, lease.stopped, lease.last) == before, "a stale close changed the lease"
                check(lease)
            else:
                motion = rng.choice(INPUTS)
                for _ in range(rng.choice([1, 1, 1, rng.randrange(1, 130)])):
                    expire(lease, idle, seen, changed, now)
                    sequence += 1
                    before = (lease.owner, lease.stopped, lease.last)
                    accepted = lease.accept(who, Command(sequence, 0, motion), now)
                    spoofed = before[0] is not None and before[0] is not who
                    idled = motion in idle.get(who, ())
                    outcomes["spoofed"] += spoofed
                    outcomes["idled"] += idled and not spoofed
                    stopped = before[1] and motion.kind == "drive"
                    assert accepted == (not spoofed and not idled and not stopped)
                    if stopped and not spoofed:
                        seen = now
                    if accepted:
                        assert lease.owner is who
                        idle.pop(who, None)
                        seen = now
                        if before[2] is None or before[2].motion != motion:
                            changed = now
                    else:
                        assert (lease.owner, lease.stopped, lease.last) == before, "a refused command changed the lease"
                    assert not lease.accept(who, Command(sequence, 0, motion), now), "a replayed sequence"
                    check(lease)
                    now += HEARTBEAT
    # A generator that stopped reaching these would prove nothing.
    assert CASES < 100 or all(outcomes.values()), outcomes
