"""The Python side of `stage/web/differential.ts`.

Reads one JSON case per line and writes one result per line, `null` when the codec rejects the
case. Floats cross as binary32 bit patterns. Only ValueError counts as a rejection.
"""

import json
import struct
import sys
from typing import Any

from moq_stage_mujoco.control import WORKSPACE, Lease, Publication, bounds, parse_control
from moq_stage_mujoco.geometry import Transform, zup_to_yup
from moq_stage_mujoco.producer import Stream
from moq_stage_mujoco.wire import CameraPose, EntityPose, StateFrame, decode_state, encode_state


def floats(bits: list[int]) -> tuple[float, ...]:
    return struct.unpack(f"<{len(bits)}f", struct.pack(f"<{len(bits)}I", *bits))


def bits(*values: float) -> list[int]:
    return list(struct.unpack(f"<{len(values)}I", struct.pack(f"<{len(values)}f", *values)))


def parse(frame: dict[str, Any]) -> StateFrame:
    entities = []
    for entity_id, flags, packed in frame["entities"]:
        x, y, z, qx, qy, qz, qw, scale = floats(packed)
        entities.append(EntityPose(entity_id, Transform((x, y, z), (qx, qy, qz, qw), scale), bool(flags)))
    cameras = []
    for index, flags, packed in frame["cameras"]:
        x, y, z, qx, qy, qz, qw, fov, near, far = floats(packed)
        cameras.append(CameraPose(index, Transform((x, y, z), (qx, qy, qz, qw)), fov, near, far, bool(flags)))
    return StateFrame(
        frame["revision"], int(frame["timestamp"]), tuple(entities), tuple(cameras), keyframe=frame["keyframe"]
    )


def render(frame: StateFrame) -> dict[str, Any]:
    return {
        "revision": frame.manifest_revision,
        "timestamp": str(frame.timestamp_us),
        "keyframe": frame.keyframe,
        "entities": [
            [e.entity_id, int(e.visible), bits(*e.transform.pos, *e.transform.quat, e.transform.uniform_scale)]
            for e in frame.entities
        ],
        "cameras": [
            [
                c.camera_index,
                int(c.director_active),
                bits(*c.transform.pos, *c.transform.quat, c.fov_deg, c.near, c.far),
            ]
            for c in frame.cameras
        ],
    }


def lease_trace(spec: dict[str, Any], steps: list[dict[str, Any]]) -> list[Any]:
    lease = Lease()
    publications = [Publication(name) for name in ("alice", "alice", "bob")]
    workspace = WORKSPACE if "bounds" in spec else None
    if workspace:
        assert spec["bounds"] == bounds()
    results = []
    for step in steps:
        publication = publications[step["who"]]
        now = step["ms"] / 1000
        before = lease.owner
        lease.expire(now)
        if step.get("close"):
            lease.close(publication)
        released = before is not None and lease.owner is None
        applied = None
        if "payload" in step:
            cmd = parse_control(step["payload"].encode(), spec["agentId"], workspace=workspace)
            if cmd and lease.accept(publication, cmd, now):
                motion = cmd.motion
                values = {}
                if motion.target:
                    x, y, z = zup_to_yup(motion.target)
                    values = {"x": x, "y": y, "z": z, "gripper": motion.gripper}
                elif motion.kind == "drive":
                    values = {"linear": motion.linear, "angular": motion.angular}
                applied = [motion.kind, values]
        results.append([released, applied, lease.status()])
    return results


def run(case: dict[str, Any]) -> Any:
    if case["op"] == "lease":
        return lease_trace(case["spec"], case["steps"])
    if case["op"] == "delta":
        stream = Stream()
        return [encode_state(stream.filter(parse(frame))).hex() for frame in case["frames"]]
    try:
        if case["op"] == "encode":
            return encode_state(parse(case["frame"])).hex()
        manifest = {"entities": [{"id": i} for i in case["entities"]], "cameras": [{}] * case["cameras"]}
        return render(decode_state(bytes.fromhex(case["hex"]), manifest))
    except ValueError:
        return None


if __name__ == "__main__":
    for line in sys.stdin:
        print(json.dumps(run(json.loads(line))))
