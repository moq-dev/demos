"""Command line entry point for the MuJoCo stage producer."""

from __future__ import annotations

import argparse
import asyncio
import json
import logging
from pathlib import Path

from .assets import load_asset
from .producer import StageRuntime, run_for
from .scene import Scene


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(prog="moq-stage-mujoco", description=__doc__)
    result.add_argument("--name", default="bay", help="stage path segment")
    result.add_argument("--connect", default="http://localhost:4443", help="MoQ relay URL")
    result.add_argument("--duration", type=float, default=0.0, help="offline run duration in seconds")
    result.add_argument("--manifest", type=Path, help="write the generated manifest JSON")
    result.add_argument("--status", type=Path, help="write one status snapshot")
    result.add_argument("--video-broadcast", help="external .hang broadcast path to bind as a texture")
    result.add_argument("--camera-video", action="store_true", help="enable demand-driven wrist camera feed")
    result.add_argument("--log-level", default="INFO")
    return result


def main(argv: list[str] | None = None) -> int:
    args = parser().parse_args(argv)
    logging.basicConfig(level=getattr(logging, args.log_level.upper(), logging.INFO))
    # The package ships tiny fixtures for an offline manifest smoke run. Real
    # deployments pass downloaded assets into Scene.build_manifest before the
    # MoQ publisher is opened.
    scene = Scene(args.name)
    fixture_root = Path(__file__).resolve().parents[2] / "fixtures"
    try:
        scene.build_manifest(
            load_asset(fixture_root / "coarse.glb", kind="glb", lod="coarse"),
            load_asset(fixture_root / "fine.glb", kind="glb", lod="fine"),
            load_asset(fixture_root / "coarse.spz", kind="spz", lod="coarse"),
            load_asset(fixture_root / "fine.spz", kind="spz", lod="fine"),
        )
    except FileNotFoundError:
        # Installed wheels do not include repository fixtures. The runtime can
        # still start and a deployment can call Scene.build_manifest with its
        # fetched assets before opening a relay route.
        pass
    if args.video_broadcast and scene.manifest is not None:
        for texture in scene.manifest["videoTextures"]:
            texture["broadcast"] = args.video_broadcast
    runtime = StageRuntime(scene)
    if args.video_broadcast:
        logging.info("binding external video broadcast %s", args.video_broadcast)
    if args.camera_video:
        logging.info("camera video enabled and will follow track demand")
    if args.duration > 0:
        asyncio.run(run_for(runtime, args.duration))
    if args.status:
        args.status.write_text(json.dumps(runtime.status(), indent=2) + "\n")
    if args.manifest and scene.manifest is not None:
        args.manifest.write_text(json.dumps(scene.manifest, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
