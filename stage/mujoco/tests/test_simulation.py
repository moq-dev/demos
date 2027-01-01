"""Exercise the native workcell with the worker dependencies installed."""

import json

import pytest

from moq_stage_mujoco.control import Command, Input, Lease, Publication
from moq_stage_mujoco.scene import Scene
from moq_stage_mujoco.simulator import HOME, HZ, RADIUS, Simulation
from moq_stage_mujoco.wire import decode_state, encode_state

pytest.importorskip("mujoco")


def test_scene_publishes_real_model_and_cameras():
    sim = Simulation()
    scene = Scene(sim, "stage/bay/cam/wrist.hang", wrist=True)
    manifest = json.loads(json.dumps(scene.manifest, allow_nan=False))
    screen, wrist = manifest["videoTextures"]
    assert screen["targetEntityId"] == sim.model.body("screen").id
    assert wrist["frustumCameraId"] == manifest["cameras"][1]["id"]
    leases = {"arm": Lease(), "rover": Lease()}
    first = sim.body_transform("rover")
    for tick in range(HZ):
        frame = decode_state(encode_state(scene.advance(leases, tick * 33333, tick == 0)), manifest)
        assert {e.entity_id for e in frame.entities} == scene.dynamic.keys()
        assert [c.director_active for c in frame.cameras] == [True, False, False, False]
        assert frame.cameras[1].transform.pos == pytest.approx(sim.camera_transform("wrist").pos)
    assert sim.data.time == pytest.approx(1)
    assert sim.body_transform("rover") != first


def test_pilot_stop_handback_and_respawn():
    sim = Simulation()
    arm, rover = Lease(), Lease()
    leases = {"arm": arm, "rover": rover}
    pilot = Publication("alice")
    assert arm.accept(pilot, Command(1, 0, Input("ik_target", (0.1, 0, 1), 1)), 0)
    assert rover.accept(Publication("bob"), Command(1, 0, Input("drive", linear=1)), 0)
    sim.step(leases)
    assert sim.speed > 0 and sim.grip > 0 and sim.point != HOME
    point = sim.point
    assert arm.accept(pilot, Command(2, 1, Input("estop")), 0.1)
    sim.step(leases)
    assert sim.point == point
    arm.expire(1.2)
    for _ in range(HZ):
        sim.step(leases)
    assert not sim.displaced and sim.phase > 0
    sim.respawn("arm")
    sim.respawn("rover")
    assert sim.point == HOME and sim.grip == sim.speed == 0
    assert tuple(sim.data.qpos[-7:-4]) == (0, -RADIUS, 0)


def test_native_track_demand_wakes_parked_simulation():
    import asyncio
    import time

    import moq

    from moq_stage_mujoco.__main__ import publish_loop
    from moq_stage_mujoco.producer import Publisher

    async def run():
        broadcast = moq.BroadcastProducer()
        sim = Simulation()
        publisher = Publisher(broadcast, Scene(sim))
        task = asyncio.create_task(publish_loop(publisher))
        try:
            async with asyncio.timeout(5):
                await asyncio.sleep(0)
                lease = publisher.leases["rover"]
                assert lease.accept(Publication("alice"), Command(1, 0, Input("estop")), time.monotonic() - 0.99)
                publisher.wake.set()
                while lease.owner:
                    await asyncio.sleep(0.005)
                assert sim.ticks == 0 and not lease.stopped
                async with publisher.state.consume() as state:
                    group = await state.next_group()
                    first = await group.read_frame()
                    assert decode_state(first.payload).keyframe
                    assert sim.ticks > 0
        finally:
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)
            if not task.cancelled():
                task.result()

    asyncio.run(run())
