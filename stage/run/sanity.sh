#!/usr/bin/env bash
set -euo pipefail

# This command is the image's no-network entrypoint. It constructs the real
# MuJoCo Simulation, Scene, and Publisher against a small in-memory relay stub,
# then proves that demand parking stops simulation ticks and wakes on demand.
# No relay connection is opened and no credential is accepted on argv.
python - <<'PY'
import sys
import types
from datetime import timedelta

import av
import moq as _real_moq


class Timestamp:
    def __init__(self, value, scale):
        self.value, self.scale = value, scale

    def to_timedelta(self):
        return timedelta(seconds=self.value / self.scale)


class Demand:
    def __init__(self):
        self.wanted_value = False

    def wanted(self):
        return self.wanted_value


class Group:
    def write_frame(self, _data, _timestamp):
        pass

    def finish(self):
        pass


class Track:
    def __init__(self):
        self._demand = Demand()
        self.groups = []

    def demand(self):
        return self._demand

    def append_group(self, _data, _timestamp):
        group = Group()
        self.groups.append(group)
        return group

    def write_frame(self, _data, _timestamp):
        pass


class VideoTrack(Track):
    def __init__(self):
        super().__init__()
        self.frames = 0

    def write_frame(self, _data, _timestamp):
        self.frames += 1


class Snapshot:
    def __init__(self, track):
        self.track = track

    def demand(self):
        return self.track.demand()

    def update(self, _value, _timestamp):
        pass


class Catalog:
    def __init__(self, _broadcast):
        pass

    def now(self):
        return Timestamp(0, 1_000_000)


class Broadcast:
    def __init__(self):
        self.tracks = {}

    def publish_track(self, name, _info):
        track = Track()
        self.tracks[name] = track
        return track


class VideoFormats:
    @staticmethod
    def h264():
        return "h264"


class VideoTrackProducer:
    @staticmethod
    def video(_broadcast, _init, target):
        return VideoTrack()


moq = types.SimpleNamespace(
    Timestamp=Timestamp,
    TrackInfo=lambda **kwargs: kwargs,
    Compression=types.SimpleNamespace(deflate=lambda: "deflate"),
    media=types.SimpleNamespace(
        CatalogProducer=Catalog,
        VideoInit=lambda *args, **kwargs: (args, kwargs),
        VideoFormat=VideoFormats,
        VideoHint=lambda **kwargs: kwargs,
        Dimensions=lambda **kwargs: kwargs,
        Named=lambda name: name,
        TrackProducer=VideoTrackProducer,
    ),
    json=types.SimpleNamespace(SnapshotProducer=lambda _broadcast, track, deltas: Snapshot(track)),
)
sys.modules["moq"] = moq

from moq_stage_mujoco.producer import Publisher
from moq_stage_mujoco.scene import Scene
from moq_stage_mujoco.simulator import Simulation

simulation = Simulation()
scene = Scene(simulation)
publisher = Publisher(Broadcast(), scene, Broadcast())
publisher.tick(0.0)
assert simulation.ticks == 0, simulation.ticks
assert publisher.last_status["parked"] is True
assert publisher.last_status["tickHz"] == 0

publisher.wrist.demand.wanted_value = True if publisher.wrist else False
publisher.tick(2 / 30)
assert publisher.wrist and publisher.wrist.track.frames > 0, "wrist camera did not encode"
publisher.wrist.demand.wanted_value = False

publisher.state_demand.wanted_value = True
publisher.tick(1 / 30)
assert simulation.ticks > 0, "state demand did not wake MuJoCo"
assert publisher.last_status["parked"] is False

publisher.state_demand.wanted_value = False
ticks = simulation.ticks
publisher.tick(2 / 30)
assert simulation.ticks == ticks, (ticks, simulation.ticks)
assert publisher.last_status["parked"] is True
assert publisher.last_status["tickHz"] == 0

if any("--connect" in arg or "MOQ_URL" in arg for arg in sys.argv):
    raise SystemExit("credential leaked into argv")
try:
    av.codec.Codec("libx264", "w")
except Exception as error:
    raise SystemExit(f"PyAV does not expose libx264: {error}") from error
print("Stage offline sanity passed: pinned producer, camera codec, and demand parking")
PY
