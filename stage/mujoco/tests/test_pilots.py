"""Exercise pilot discovery against an in-memory MoQ stub."""

import asyncio
import json
import sys
from types import SimpleNamespace
from unittest.mock import MagicMock

import pytest

from moq_stage_mujoco.__main__ import controls, follow
from moq_stage_mujoco.control import Lease, Publication


class MoqError(Exception):
    pass


@pytest.fixture(autouse=True)
def moq(monkeypatch):
    stub = MagicMock(Error=MoqError)
    stub.is_shutdown.return_value = True
    monkeypatch.setitem(sys.modules, "moq", stub)


class Group:
    def __init__(self, *frames):
        self.frames = list(frames)

    async def __aenter__(self):
        return self

    async def __aexit__(self, *exc):
        pass

    async def read_frame(self):
        frame = self.frames.pop(0) if self.frames else None
        if isinstance(frame, Exception):
            raise frame
        return frame


class Track:
    """A control track fed by its queue. None ends it."""

    def __init__(self):
        self.groups = asyncio.Queue()

    async def subscribe_track(self, name, subscription):
        return self

    async def __aenter__(self):
        return self

    async def __aexit__(self, *exc):
        pass

    def __aiter__(self):
        return self

    async def __anext__(self):
        group = await self.groups.get()
        if group is None:
            raise StopAsyncIteration
        return group

    def drive(self, sequence, linear):
        command = {"type": "drive", "sequence": sequence, "linear": linear, "angular": 0}
        command["timestamps"] = [{"label": "sent", "ts": sequence}]
        self.groups.put_nowait(Group(SimpleNamespace(payload=json.dumps(command).encode())))


async def settle():
    for _ in range(20):
        await asyncio.sleep(0)


def rover():
    lease = Lease()
    return lease, SimpleNamespace(leases={"rover": lease}, wake=asyncio.Event())


def test_failed_group_keeps_the_pilot():
    async def run():
        lease, publisher = rover()
        track = Track()
        task = asyncio.create_task(controls(publisher, track, "rover", Publication("alice")))
        track.drive(1, 0.1)
        track.groups.put_nowait(Group(MoqError("dropped")))
        track.drive(2, 0.2)
        await settle()
        assert lease.last and lease.last.sequence == 2
        track.groups.put_nowait(None)
        await task
        assert lease.owner is None

    asyncio.run(run())


def test_copied_pilot_path_cannot_take_or_release_the_lease():
    async def run():
        lease, publisher = rover()
        available = asyncio.Queue()

        class Following:
            async def __aenter__(self):
                return self

            async def __aexit__(self, *exc):
                pass

            async def available(self):
                value = await available.get()
                if isinstance(value, Exception):
                    raise value
                return value

        client = SimpleNamespace(follow=lambda path: Following())
        task = asyncio.create_task(follow(client, publisher, "path", "rover", "alice"))
        alice, copy = Track(), Track()
        available.put_nowait(alice)
        alice.drive(1, 0.1)
        await settle()
        owner = lease.owner
        assert owner is not None

        available.put_nowait(copy)
        copy.drive(100, -1)
        await settle()
        assert lease.owner is owner and lease.motion.linear == 0.1
        available.put_nowait(None)
        await settle()
        alice.drive(2, 0.2)
        await settle()
        assert lease.owner is owner and lease.motion.linear == 0.2

        # A real successor waits only for the old publication to end.
        successor = Track()
        available.put_nowait(successor)
        alice.groups.put_nowait(None)
        await settle()
        assert lease.owner is None
        successor.drive(1, 0.3)
        await settle()
        assert lease.last.motion.linear == 0.3
        successor.groups.put_nowait(None)
        available.put_nowait(MoqError("shutdown"))
        await task

    asyncio.run(run())


def test_follow_retries_back_off_and_reset(monkeypatch):
    from unittest.mock import AsyncMock

    async def run():
        _, publisher = rover()
        following = MagicMock()
        following.__aenter__.return_value = following
        following.available = AsyncMock(side_effect=[MoqError()] * 9 + [None, MoqError(), MoqError()])
        sys.modules["moq"].is_shutdown.side_effect = [False] * 10 + [True]
        pause = AsyncMock()
        monkeypatch.setattr(asyncio, "sleep", pause)
        await follow(SimpleNamespace(follow=lambda _: following), publisher, "path", "rover", "alice")
        assert [call.args[0] for call in pause.await_args_list] == [0.05, 0.1, 0.2, 0.4, 0.8, 1.6, 2, 2, 2, 0.05]

    asyncio.run(run())


def test_discovery_reclaims_finished_slots_and_paths(monkeypatch):
    from moq_stage_mujoco import __main__ as worker

    class Present:
        def __init__(self, pilot):
            self.announce = SimpleNamespace(prefix=f"viewer/stage/bay/rover/{pilot}")

    class Absent(Present):
        pass

    async def run():
        _, publisher = rover()
        events = Track()
        starts = []
        done = asyncio.Event()

        async def watch(client, publisher, path, agent, pilot):
            starts.append(pilot)
            if len(starts) == 1:
                await done.wait()
            else:
                await asyncio.Future()

        monkeypatch.setattr(worker, "follow", watch)
        monkeypatch.setattr(worker, "MAX_PILOTS", 2)
        sys.modules["moq"].AnnounceEventPresent = Present
        sys.modules["moq"].AnnounceEventAbsent = Absent
        task = asyncio.create_task(worker.discover(SimpleNamespace(announced=lambda _: events), publisher, "bay"))
        for name in ("alice", "alice", "bob", "other"):
            events.groups.put_nowait(Present(name))
        await settle()
        assert starts == ["alice", "bob"]
        done.set()
        await settle()
        assert starts == ["alice", "bob", "other"]
        events.groups.put_nowait(Absent("other"))
        events.groups.put_nowait(Present("alice"))
        await settle()
        assert starts == ["alice", "bob", "other", "alice"]
        events.groups.put_nowait(Absent("alice"))
        events.groups.put_nowait(Present("alice"))
        await settle()
        assert starts[-2:] == ["alice", "alice"]
        events.groups.put_nowait(None)
        await task

    asyncio.run(run())
