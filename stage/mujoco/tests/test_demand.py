"""Exercise the actual publisher with an in-memory MoQ stub."""

import sys
from datetime import timedelta
from unittest.mock import MagicMock

from moq_stage_mujoco.assets import CHUNK
from moq_stage_mujoco.geometry import Transform
from moq_stage_mujoco.producer import MICRO, Publisher, Stream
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


def test_publisher_parking_groups_and_timestamp(monkeypatch):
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
