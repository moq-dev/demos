"""Deterministic robotics-bay manifest and state model."""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from typing import Any

from .assets import Asset
from .geometry import Transform
from .wire import CameraPose, EntityPose, StateFrame


def _ref(asset: Asset) -> dict[str, Any]:
    return {"track": asset.track, "sha256": asset.sha256, "bytes": asset.bytes}


@dataclass
class Scene:
    name: str = "bay"
    revision: int = 1
    target_hz: float = 30.0
    assets: dict[str, dict[str, Any]] | None = None
    manifest: dict[str, Any] | None = None

    def build_manifest(self, coarse_glb: Asset, fine_glb: Asset, coarse_spz: Asset, fine_spz: Asset) -> dict[str, Any]:
        assets = {
            "arm": {"kind": "glb", "lods": {"coarse": _ref(coarse_glb), "fine": _ref(fine_glb)}},
            "rover": {"kind": "glb", "lods": {"coarse": _ref(coarse_glb), "fine": _ref(fine_glb)}},
            "bay": {"kind": "spz", "lods": {"coarse": _ref(coarse_spz), "fine": _ref(fine_spz)}},
        }
        identity = {"pos": [0, 0, 0], "quat": [0, 0, 0, 1], "uniformScale": 1}
        manifest: dict[str, Any] = {
            "version": 1,
            "revision": self.revision,
            "bounds": {"min": [-5, 0, -5], "max": [5, 4, 5]},
            "targetHz": self.target_hz,
            "cameraPolicy": {
                "defaultCamera": "director",
                "allowFreeCam": True,
                "freeCamBounds": {"min": [-5, 0, -5], "max": [5, 4, 5]},
            },
            "assets": assets,
            "environment": {
                "splatAssetId": "bay",
                "transform": identity,
                "skyColor": [0.08, 0.12, 0.18],
                "ambientIntensity": 0.6,
                "directionalLight": {"direction": [-0.4, -1, -0.2], "color": [1, 0.95, 0.9], "intensity": 1},
            },
            "entities": [
                {
                    "id": 1,
                    "name": "Workbench",
                    "kind": "static",
                    "initialTransform": {"pos": [0, 0.8, 0], "quat": [0, 0, 0, 1], "uniformScale": 1},
                    "proxyBox": {"min": [-1.5, 0, -0.8], "max": [1.5, 1.6, 0.8]},
                },
                {
                    "id": 2,
                    "name": "Arm",
                    "kind": "robot",
                    "assetId": "arm",
                    "initialTransform": {"pos": [0, 0.8, 0], "quat": [0, 0, 0, 1], "uniformScale": 1},
                    "controllable": {
                        "agentId": "arm",
                        "kind": "ik_target",
                        "bounds": {"min": [-1.2, 0.8, -1.0], "max": [1.2, 2.6, 1.0]},
                    },
                },
                {
                    "id": 3,
                    "name": "Rover",
                    "kind": "robot",
                    "assetId": "rover",
                    "initialTransform": {"pos": [-2, 0.1, 2], "quat": [0, 0, 0, 1], "uniformScale": 1},
                    "controllable": {"agentId": "rover", "kind": "drive"},
                },
                {
                    "id": 4,
                    "name": "Monitor",
                    "kind": "screen",
                    "assetId": "arm",
                    "initialTransform": {"pos": [0, 2.5, -3], "quat": [0, 0, 0, 1], "uniformScale": 1},
                },
            ],
            "cameras": [
                {"id": "director", "label": "Director", "fovDeg": 60, "near": 0.1, "far": 100},
                {
                    "id": "arm/wrist",
                    "label": "Arm wrist",
                    "entityId": 2,
                    "localOffset": {"pos": [0, 0.6, 0], "quat": [0, 0, 0, 1], "uniformScale": 1},
                    "fovDeg": 65,
                    "near": 0.05,
                    "far": 50,
                },
                {
                    "id": "rover/front",
                    "label": "Rover front",
                    "entityId": 3,
                    "localOffset": {"pos": [0, 0.3, -0.35], "quat": [0, 0, 0, 1], "uniformScale": 1},
                    "fovDeg": 70,
                    "near": 0.05,
                    "far": 50,
                },
            ],
            "videoTextures": [
                {
                    "id": "monitor",
                    "targetEntityId": 4,
                    "meshName": "screen",
                    "broadcast": f"stage/{self.name}/cam/wrist.hang",
                    "rendition": "main",
                    "aspect": 4 / 3,
                    "frustumCameraId": "arm/wrist",
                }
            ],
        }
        self.assets = assets
        self.manifest = manifest
        return manifest

    def manifest_json(self) -> bytes:
        if self.manifest is None:
            raise RuntimeError("manifest has not been built")
        return json.dumps(self.manifest, separators=(",", ":"), sort_keys=True).encode()

    def state(
        self, timestamp_us: int, *, keyframe: bool = True, rover: Transform | None = None, arm: Transform | None = None
    ) -> StateFrame:
        identity = Transform()
        entities = [
            EntityPose(2, arm or Transform((0, 0.8, 0), identity.quat)),
            EntityPose(3, rover or Transform((-2, 0.1, 2), identity.quat)),
        ]
        cameras = [
            CameraPose(0, Transform((0, 3, 6)), 60, 0.1, 100, True),
            CameraPose(2, Transform((-2, 0.4, 1.65)), 70, 0.05, 50),
        ]
        return StateFrame(self.revision, timestamp_us, tuple(entities), tuple(cameras), keyframe)

    @staticmethod
    def asset_id(data: bytes) -> str:
        return hashlib.sha256(data).hexdigest()
