"""Bind the model's local meshes, world body poses and cameras to Stage v1."""

from __future__ import annotations

from math import atan2, cos, hypot, sin
from typing import Any

from .assets import Assets, bay_spz, glb
from .control import Lease, bounds
from .geometry import Transform, quat_multiply
from .simulator import HZ, Simulation
from .wire import CameraPose, EntityPose, StateFrame

CAMERAS = (("director", "Director"), ("arm/wrist", "Wrist"), ("rover/front", "Front"), ("bay/overview", "Overview"))
STATIC = {"bench", "display", "screen"}
ROVER = {"rover", "fl", "fr", "bl", "br"}


def director(time: float, target: tuple[float, float, float]) -> Transform:
    # Arc across the open side of the hangar. Keep the back wall in the shot.
    angle = 0.45 + 0.62 * sin(time * 0.17)
    x, y, z = 3.65 * sin(angle), 2.45 + 0.28 * cos(time * 0.23), 3.65 * cos(angle)
    dx, dy, dz = x - target[0], y - target[1], z - target[2]
    yaw = atan2(dx, dz) / 2
    pitch = -atan2(dy, hypot(dx, dz)) / 2
    return Transform((x, y, z), quat_multiply((0, sin(yaw), 0, cos(yaw)), (sin(pitch), 0, 0, cos(pitch))))


class Scene:
    def __init__(self, simulation: Simulation, video: str | None = None, *, wrist: bool = False) -> None:
        self.simulation = simulation
        self.assets = Assets()
        self.assets.add("bay", "spz", bay_spz(False), bay_spz(True))
        model = simulation.model
        self.dynamic: dict[int, str] = {}
        self.target = (0.0, 0.85, 0.0)
        entities = []
        for i in range(1, model.nbody):
            body = model.body(i)
            name = body.name
            pose = simulation.body_transform(name)
            entity: dict[str, Any] = {
                "id": i,
                "name": name,
                "initialTransform": {"pos": pose.pos, "quat": pose.quat, "uniformScale": 1},
            }
            if body.geomnum[0]:
                self.assets.add(name, "glb", glb(model, body, fine=False), glb(model, body, fine=True))
                entity["assetId"] = name
            if name in STATIC:
                entity["kind"] = "screen" if name == "screen" else "static"
            else:
                self.dynamic[i] = name
                if name in ("parcel", "spare"):
                    entity["kind"] = "dynamic"
                else:
                    entity["kind"] = "robot"
                    entity["controllable"] = (
                        {"agentId": "rover", "kind": "drive"}
                        if name in ROVER
                        else {"agentId": "arm", "kind": "ik_target", "bounds": bounds()}
                    )
            entities.append(entity)
        self.fovs = [58.0, *(float(model.camera(name).fovy[0]) for name in ("wrist", "front", "overview"))]
        cameras = [
            {"id": ident, "label": label, "fovDeg": self.fovs[i], "near": 0.01, "far": 30}
            for i, (ident, label) in enumerate(CAMERAS)
        ]
        textures = []
        if video:
            texture: dict[str, Any] = {
                "id": "monitor",
                "targetEntityId": model.body("screen").id,
                "meshName": "screen",
                "broadcast": video,
            }
            textures.append(texture)
            if wrist:
                texture.update(aspect=4 / 3, rendition="main")
                # A frustum binding draws on the camera's billboard instead of the target mesh.
                textures.append(
                    {
                        "id": "pov",
                        "targetEntityId": int(model.camera("wrist").bodyid[0]),
                        "broadcast": video,
                        "aspect": 4 / 3,
                        "rendition": "main",
                        "frustumCameraId": "arm/wrist",
                    }
                )
        box = {"min": [-4, 0, -4], "max": [4, 4, 4]}
        self.manifest = {
            "version": 1,
            "revision": 1,
            "targetHz": HZ,
            "bounds": box,
            "cameraPolicy": {"defaultCamera": "director", "allowFreeCam": True, "freeCamBounds": box},
            "assets": self.assets.manifest,
            "entities": entities,
            "cameras": cameras,
            "videoTextures": textures,
            "environment": {
                "splatAssetId": "bay",
                "skyColor": [0.04, 0.08, 0.14],
                "ambientIntensity": 0.85,
                "directionalLight": {"direction": [-0.4, -1, -0.3], "color": [1, 0.95, 0.89], "intensity": 1.7},
            },
        }

    def advance(self, leases: dict[str, Lease], timestamp_us: int, keyframe: bool) -> StateFrame:
        sim = self.simulation
        sim.step(leases)
        entities = tuple(EntityPose(i, sim.body_transform(name)) for i, name in self.dynamic.items())
        # Ease the focus towards active pilots without jumping at lease boundaries.
        x, y, z = sim.body_transform("rover").pos
        weight = 0.55 if leases["rover"].owner and not leases["arm"].owner else 0.24
        goal = (weight * x, (1 - weight) * 1.05 + weight * y, weight * z)
        x, y, z = (a + 0.07 * (b - a) for a, b in zip(self.target, goal, strict=True))
        self.target = (x, y, z)
        poses = [
            director(sim.ticks / HZ, self.target),
            *(sim.camera_transform(n) for n in ("wrist", "front", "overview")),
        ]
        cameras = tuple(CameraPose(i, pose, self.fovs[i], 0.01, 30, i == 0) for i, pose in enumerate(poses))
        return StateFrame(self.manifest["revision"], timestamp_us, entities, cameras, keyframe)
