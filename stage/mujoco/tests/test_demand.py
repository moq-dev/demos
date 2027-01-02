"""Exercise the actual publisher with an in-memory MoQ stub."""

import sys
from datetime import timedelta
from unittest.mock import MagicMock

import pytest

from moq_stage_mujoco.assets import CHUNK
from moq_stage_mujoco.geometry import Transform
from moq_stage_mujoco.producer import KEYFRAME_INTERVAL_US, MICRO, Publisher, Stream
from moq_stage_mujoco.wire import CameraPose, EntityPose, StateFrame, decode_state


def test_deltas_accumulate_and_include_flags():
    stream = Stream()

    def sample(x, active=False, key=False, visible=True):
        pose = Transform((x, 0, 0))
        return stream.filter(
            StateFrame(1, 0, (EntityPose(1, pose, visible),), (CameraPose(0, pose, 60, 0.01, 30, active),), key)
        )

    assert sample(0, key=True).entities
    assert not sample(0.0004).entities
    assert sample(0.0006).entities
    assert not sample(0.0007).cameras
    assert sample(0.0007, True, visible=False).cameras
    assert sample(0.0007, True).entities
    assert sample(0.0007, True, key=True).entities


def test_stream_keyframes_and_rejection_preserve_baseline():
    stream = Stream()
    origin = Transform((0, 0, 0))
    moved = Transform((1, 0, 0))
    ent0 = EntityPose(1, origin, True)
    cam0 = CameraPose(0, origin, 60, 0.01, 30, True)
    cam1 = CameraPose(1, origin, 60, 0.01, 30, False)

    # First frame is forced to a keyframe even when keyframe=False.
    first = stream.filter(StateFrame(1, 0, (ent0,), (cam0, cam1), False))
    assert first.keyframe and len(first.entities) == 1 and len(first.cameras) == 2

    # Rejected frames (duplicate unchanged ID, invalid clips, invalid keyframe, multiple directors)
    # must raise ValueError without mutating baseline, start timestamp, or revision.
    with pytest.raises(ValueError):
        stream.filter(StateFrame(1, 33_333, (ent0, ent0), (cam0,), False))
    with pytest.raises(ValueError):
        stream.filter(
            StateFrame(1, 66_666, (EntityPose(1, moved, True),), (CameraPose(0, origin, 60, 1.0, 1.0, True),))
        )
    with pytest.raises(ValueError):
        stream.filter(
            StateFrame(2, 1_000_000, (EntityPose(1, moved, True),), (CameraPose(0, origin, 60, 1.0, 1.0, True),), True)
        )
    with pytest.raises(ValueError):
        stream.filter(StateFrame(1, 99_999, (ent0,), (cam0, CameraPose(1, origin, 60, 0.01, 30, True)), False))

    assert stream.start == 0 and stream.revision == 1
    assert stream.entities == {1: ent0} and stream.cameras == {0: cam0, 1: cam1}

    # Unchanged frame right before the periodic keyframe boundary stays an empty delta.
    before = stream.filter(StateFrame(1, KEYFRAME_INTERVAL_US - 1, (ent0,), (cam0, cam1), False))
    assert not before.keyframe and not before.entities and not before.cameras

    # At KEYFRAME_INTERVAL_US (< 1 s at 30 Hz), emit a full keyframe.
    periodic = stream.filter(StateFrame(1, KEYFRAME_INTERVAL_US, (ent0,), (cam0, cam1), False))
    assert periodic.keyframe and len(periodic.entities) == 1 and len(periodic.cameras) == 2

    # A revision bump forces a full keyframe even within the interval.
    revised = stream.filter(StateFrame(2, KEYFRAME_INTERVAL_US + 33_333, (ent0,), (cam0, cam1), False))
    assert revised.keyframe and revised.manifest_revision == 2 and len(revised.entities) == 1


def setup_publisher(monkeypatch):
    moq = MagicMock()
    monkeypatch.setitem(sys.modules, "moq", moq)
    moq.Timestamp.side_effect = lambda value, scale: (value, scale)
    moq.TrackInfo.side_effect = lambda **kwargs: kwargs
    moq.json.SnapshotProducer.side_effect = lambda broadcast, track, deltas: track
    tracks = {name: MagicMock() for name in ["state", "status", "manifest", "assets/test"]}
    broadcast = MagicMock()
    broadcast.publish_track.side_effect = lambda name, info: tracks[name]
    now = moq.media.CatalogProducer.return_value.now.return_value
    scene = MagicMock()
    scene.manifest = {"revision": 1}
    scene.assets.tracks = {"assets/test": b"x" * (CHUNK + 1)}
    scene.advance.side_effect = lambda leases, us, key: StateFrame(1, us, (), (), key)
    return moq, broadcast, scene, tracks, now


def test_publisher_parking_groups_and_timestamp(monkeypatch):
    moq, broadcast, scene, tracks, now = setup_publisher(monkeypatch)
    pub = Publisher(broadcast, scene)
    asset = tracks["assets/test"]
    asset.append_group.assert_called_once_with(b"x" * CHUNK, (0, MICRO))
    group = asset.append_group.return_value
    group.write_frame.assert_called_once_with(b"x", (1, MICRO))
    group.finish.assert_called_once()
    assert all(call.kwargs == {"deltas": False} for call in moq.json.SnapshotProducer.call_args_list)
    assert broadcast.publish_track.call_args_list[0].args[1]["max_age"] == timedelta(seconds=1)

    pub.wrist = MagicMock()

    def tick(t, state=False, status=False, camera=False):
        now.to_timedelta.return_value = timedelta(seconds=t)
        pub.state_demand.wanted.return_value = state
        pub.status_demand.wanted.return_value = status
        pub.wrist.demand.wanted.return_value = camera
        pub.tick(t)

    tick(0)
    tick(1)
    scene.advance.assert_not_called()
    tracks["status"].update.assert_called_once()
    tick(2, camera=True)
    data, stamp = tracks["state"].append_group.call_args.args
    assert decode_state(data).keyframe and stamp == (2 * MICRO, MICRO)
    tick(2.03, status=True)
    delta = tracks["state"].append_group.return_value.write_frame.call_args.args[0]
    assert not decode_state(delta).keyframe
    tick(3, state=True)
    tick(3.1)
    assert pub.last_status["parked"] and pub.last_status["tickHz"] == 0
    tick(3.2, state=True)
    assert tracks["state"].append_group.call_count == 3
    assert scene.advance.call_count == 4


def test_frozen_clock_across_park_wake_and_new_publisher(monkeypatch):
    _, broadcast, scene, tracks, now = setup_publisher(monkeypatch)
    now.to_timedelta.return_value = timedelta(0)
    pub = Publisher(broadcast, scene)
    pub.wrist = MagicMock()
    pub.wrist.demand.wanted.return_value = False
    pub.status_demand.wanted.return_value = False
    for watching in (True, True, True, False, True):
        pub.state_demand.wanted.return_value = watching
        pub.tick(0)

    # Two deltas advance state alone. Parking advances status alone, then wake opens a new group.
    first, wake = tracks["state"].append_group.call_args_list
    deltas = tracks["state"].append_group.return_value.write_frame.call_args_list
    assert len(deltas) == 2
    for us, write in enumerate([first, *deltas, wake]):
        data, stamp = write.args
        assert stamp == (us, MICRO)
        assert decode_state(data).timestamp_us == us
        assert pub.wrist.publish.call_args_list[us].args == (scene.simulation, stamp)
    assert pub.wrist.publish.call_count == 4
    assert [call.args[1] for call in tracks["status"].update.call_args_list] == [(0, MICRO), (1, MICRO), (2, MICRO)]

    _, broadcast, scene, tracks, now = setup_publisher(monkeypatch)
    now.to_timedelta.return_value = timedelta(0)
    fresh = Publisher(broadcast, scene)
    fresh.state_demand.wanted.return_value = True
    fresh.tick(0)
    assert tracks["state"].append_group.call_args.args[1] == (0, MICRO)
    assert tracks["status"].update.call_args.args[1] == (0, MICRO)


def test_rapid_reconnect_between_demand_notifications(monkeypatch):
    import asyncio

    from moq_stage_mujoco.__main__ import publish_loop

    async def run():
        _, broadcast, scene, _, now = setup_publisher(monkeypatch)
        now.to_timedelta.return_value = timedelta(0)
        pub = Publisher(broadcast, scene)
        changes = asyncio.Queue()
        pub.state_demand.wanted_changed = changes.get
        pub.status_demand.wanted_changed = asyncio.Queue().get
        pub.status_demand.wanted.return_value = False
        pub.state_demand.wanted.return_value = True
        changes.put_nowait(True)
        ticks, resume = asyncio.Queue(), asyncio.Queue()

        async def pause(delay):
            ticks.put_nowait(scene.advance.call_count)
            await resume.get()

        monkeypatch.setattr(asyncio, "sleep", pause)
        task = asyncio.create_task(publish_loop(pub))
        try:
            async with asyncio.timeout(2):
                assert await ticks.get() == 1
                # Demand drops for one tick, then returns before the watcher
                # polls. Its last result remains true and no event follows.
                pub.state_demand.wanted.return_value = False
                resume.put_nowait(None)
                assert await ticks.get() == 2
                pub.state_demand.wanted.return_value = True
                resume.put_nowait(None)
                assert await ticks.get() == 3
        finally:
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)
            if not task.cancelled():
                task.result()

    asyncio.run(run())
