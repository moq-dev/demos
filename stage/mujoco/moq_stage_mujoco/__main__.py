"""Publish a headless MuJoCo bay with optional monitor video."""

from __future__ import annotations

import argparse
import asyncio
import logging
import os
import signal
import time
from collections import OrderedDict
from contextlib import AsyncExitStack
from datetime import timedelta
from functools import partial
from typing import Any

from .control import Publication, parse_control
from .producer import Publisher
from .scene import Scene
from .simulator import HZ, Simulation

log = logging.getLogger(__name__)
MAX_PILOTS = 64


async def session_health(client: Any) -> None:
    """Fail the process when the relay session closes so supervision restarts it."""
    session = client.session
    if session is None:
        raise RuntimeError("relay session is not connected")
    await session.closed()
    raise RuntimeError("relay session closed")


async def controls(publisher: Publisher, broadcast: Any, agent: str, publication: Publication) -> None:
    import moq  # type: ignore[import-not-found]

    lease = publisher.leases[agent]
    try:
        subscription = moq.Subscription(
            delay=moq.Delay(max=timedelta(milliseconds=250)), ranges=[moq.Range(order=moq.Order.ASCENDING)]
        )
        async with await broadcast.subscribe_track("control", subscription) as track:
            async for group in track:
                async with group:
                    try:
                        async with asyncio.timeout(0.25):
                            frame = await group.read_frame()
                            if frame is None or await group.read_frame() is not None:
                                continue
                    except (TimeoutError, moq.Error):
                        # A lost group must not end the pilot. The track reports its own end.
                        continue
                command = parse_control(frame.payload, agent)
                if command and lease.accept(publication, command, time.monotonic()):
                    publisher.wake.set()
                    if command.motion.kind == "respawn":
                        publisher.scene.simulation.respawn(agent)
    except moq.Error as error:
        log.info("control track for %s ended (%s)", publication.pilot, error)
    finally:
        lease.close(publication)


async def follow(client: Any, publisher: Publisher, path: str, agent: str, pilot: str) -> None:
    import moq  # type: ignore[import-not-found]

    # Every new availability denotes a different publisher, even at the same pilot path.
    lease = publisher.leases[agent]
    runs: dict[Publication, asyncio.Task[None]] = {}
    backoff = 0.05
    async with client.follow(path) as following, asyncio.TaskGroup() as tasks:
        while True:
            try:
                broadcast = await following.available()
                backoff = 0.05
            except moq.Error as error:
                if moq.is_shutdown(error):
                    for task in runs.values():
                        task.cancel()
                    return
                log.info("pilot %s unavailable (%s)", pilot, error)
                await asyncio.sleep(backoff)
                backoff = min(backoff * 2, 2.0)
                continue
            # Anyone can publish at a visible pilot path. The leaseholder keeps its run until
            # its own track ends, so a copy cannot release or take the lease.
            replaced = [publication for publication in runs if lease.owner is not publication]
            for publication in replaced:
                runs[publication].cancel()
            await asyncio.gather(*(runs.pop(publication) for publication in replaced), return_exceptions=True)
            if broadcast is not None:
                publication = Publication(pilot)
                runs[publication] = tasks.create_task(controls(publisher, broadcast, agent, publication))


async def discover(client: Any, publisher: Publisher, name: str) -> None:
    import moq  # type: ignore[import-not-found]

    prefix = f"viewer/stage/{name}"
    pilots: dict[str, asyncio.Task[None]] = {}
    waiting: OrderedDict[str, tuple[str, str]] = OrderedDict()

    async with client.announced(prefix) as events, asyncio.TaskGroup() as tasks:

        def start(path: str, agent: str, pilot: str) -> None:
            task = tasks.create_task(follow(client, publisher, path, agent, pilot))
            pilots[path] = task
            task.add_done_callback(partial(finished, path))

        def finished(path: str, task: asyncio.Task[None]) -> None:
            if pilots.get(path) is not task:
                return
            del pilots[path]
            if waiting and (task.cancelled() or task.exception() is None):
                next_path, (agent, pilot) = waiting.popitem(last=False)
                start(next_path, agent, pilot)

        try:
            async for event in events:
                if not isinstance(event, (moq.AnnounceEventPresent, moq.AnnounceEventAbsent)):
                    continue
                path = event.announce.prefix
                agent, _, pilot = path.removeprefix(prefix + "/").partition("/")
                if agent not in publisher.leases or not pilot or "/" in pilot:
                    continue
                if isinstance(event, moq.AnnounceEventAbsent):
                    waiting.pop(path, None)
                    if task := pilots.get(path):
                        task.cancel()
                        await asyncio.gather(task, return_exceptions=True)
                elif path not in pilots or pilots[path].done():
                    if len(pilots) < MAX_PILOTS or path in pilots:
                        start(path, agent, pilot)
                    elif len(waiting) < MAX_PILOTS:
                        waiting[path] = agent, pilot
        finally:
            waiting.clear()
            for task in pilots.values():
                task.cancel()


async def run(args: argparse.Namespace) -> None:
    import moq  # type: ignore[import-not-found]

    connect = args.connect or os.environ.get("MOQ_URL")
    if not connect:
        raise SystemExit("set MOQ_URL or pass --connect for local development")
    path = f"stage/{args.name}"
    wrist = f"{path}/cam/wrist.hang" if args.camera_video else None
    scene = Scene(Simulation(), wrist or args.video_broadcast, wrist=bool(wrist))
    async with moq.connect(connect) as client, AsyncExitStack() as routes:
        route = await routes.enter_async_context(client.route(path, hidden=True))
        camera = await routes.enter_async_context(client.route(wrist, hidden=True)) if wrist else None
        publisher = Publisher(route.broadcast, scene, camera.broadcast if camera else None)
        publisher.tick(time.monotonic())
        if camera:
            camera.announce()
        route.announce()
        log.info("published %s", path)
        async with asyncio.TaskGroup() as tasks:
            tasks.create_task(session_health(client))
            tasks.create_task(discover(client, publisher, args.name))
            await publish_loop(publisher)


async def publish_loop(publisher: Publisher) -> None:
    # Only park on a transition the watcher observed. A separate wanted()
    # sample could catch a brief disconnect that wanted_changed() coalesces.
    wanted: set[int] = set()

    async def watch(index: int, demand: Any) -> None:
        while True:
            if await demand.wanted_changed():
                wanted.add(index)
                publisher.wake.set()
            else:
                wanted.discard(index)

    async with asyncio.TaskGroup() as tasks:
        for index, demand in enumerate(publisher.demands()):
            tasks.create_task(watch(index, demand))
        deadline = time.monotonic()
        while True:
            publisher.tick(time.monotonic(), watching=bool(wanted))
            if not wanted:
                # Keep deadlines live for control-only pilots without ticking physics.
                while not wanted:
                    publisher.wake.clear()
                    now = time.monotonic()
                    for lease in publisher.leases.values():
                        lease.expire(now)
                    expiry = min((lease.deadline for lease in publisher.leases.values() if lease.owner), default=None)
                    try:
                        async with asyncio.timeout(None if expiry is None else expiry - now):
                            await publisher.wake.wait()
                    except TimeoutError:
                        pass
                deadline = time.monotonic()
                continue
            # A render can use part of the following tick. Preserve the 30 Hz
            # schedule across that tick, but never catch up a long stall.
            deadline = max(deadline + 1 / HZ, time.monotonic() - 1 / HZ)
            await asyncio.sleep(deadline - time.monotonic())


def main() -> None:
    parser = argparse.ArgumentParser(prog="moq-stage-mujoco", description=__doc__)
    parser.add_argument("--connect", help="MoQ relay URL (prefer MOQ_URL so credentials stay out of argv)")
    parser.add_argument("--name", default="bay", help="stage path segment")
    video = parser.add_mutually_exclusive_group()
    video.add_argument("--video-broadcast", help="existing .hang broadcast path for the monitor")
    video.add_argument("--camera-video", action="store_true", help="publish the wrist camera while watched")
    args = parser.parse_args()
    if not args.name or "/" in args.name or "\\" in args.name:
        parser.error("--name must be a single path segment")
    logging.basicConfig(level=logging.INFO)

    def terminate(_signum: int, _frame: object) -> None:
        raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, terminate)
    try:
        asyncio.run(run(args))
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
