#!/usr/bin/env python3
"""Offline fleet scene checks that run on hosts without Godot or a GPU."""
from __future__ import annotations
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Licences that let us redistribute a model and stream pictures of it.
COMPATIBLE = {"CC0 1.0", "MIT", "CC BY 4.0"}
COMMIT = re.compile(r"/[0-9a-f]{40}/")

def check_assets() -> None:
    """Every pinned model has a compatible licence and an author, and nothing else is loaded."""
    assets = json.loads((ROOT / "assets.json").read_text())
    rows = {}
    for line in (ROOT / "ASSETS.md").read_text().splitlines():
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) == 6 and cells[0].startswith("`"):
            rows[cells[0].strip("`")] = cells[1:]
    assert rows.keys() == assets.keys(), f"ASSETS.md lists {sorted(rows)}, assets.json {sorted(assets)}"
    for name, asset in assets.items():
        source, author, license_, evidence, digest = rows[name]
        assert COMMIT.search(asset["url"]), f"{name} is not pinned to a commit"
        assert COMMIT.search(asset["url"])[0].strip("/") in source, f"{name} source is a different commit"
        assert COMMIT.search(evidence), f"{name} licence evidence is not pinned to a commit"
        assert author and license_ in COMPATIBLE, f"{name} has no compatible licence: {license_!r}"
        assert digest == f"`{asset['sha256']}`", f"{name} checksum differs"
    loaded = {
        name for script in ROOT.glob("*.gd")
        for name in re.findall(r"""res://assets/([^"']+)""", script.read_text())
    }
    assert loaded == assets.keys(), f"the scene loads {sorted(loaded)}"

def check_layout() -> None:
    """The map uses the same metre coordinates, IDs and altitude bounds as the scene."""
    source = ROOT / "yard_layout.json"
    assert source.read_bytes() == (ROOT.parent / "web/src/yard_layout.json").read_bytes()
    yard = json.loads(source.read_text())
    bounds = yard["bounds"]
    aerial = json.loads((ROOT / "yard_aerial.json").read_text())
    assert aerial == {key: bounds[key] for key in ("minX", "maxX", "minZ", "maxZ")}
    # cwebp's opaque lossy VP8 frame carries its little-endian dimensions at byte 26.
    image = (ROOT / "yard_aerial.webp").read_bytes()
    assert image[:4] == b"RIFF" and image[8:16] == b"WEBPVP8 " and image[23:26] == b"\x9d\x01\x2a"
    assert int.from_bytes(image[26:28], "little") == 12 * (aerial["maxX"] - aerial["minX"])
    assert int.from_bytes(image[28:30], "little") == 12 * (aerial["maxZ"] - aerial["minZ"])
    assert set(yard["agents"]) == {
        f"{kind}-{index:02}" for kind, count in (("car", 6), ("robot", 5), ("drone", 5))
        for index in range(1, count + 1)
    }
    assert {group["kind"] for group in yard["boxes"]} == {
        "warehouse", "roof", "door", "bumper", "dock", "container", "pallet", "crate"
    }
    assert {post["kind"] for post in yard["posts"]} == {"bollard", "pole"}
    for group in yard["boxes"]:
        assert group["centers"] and all(d > 0 for d in group["size"])
        for point in group["centers"]:
            for coordinate, extent, low, high in zip(
                point, group["size"], ("minX", "floor", "minZ"), ("maxX", "ceiling", "maxZ"), strict=True
            ):
                assert bounds[low] <= coordinate - extent / 2 <= coordinate + extent / 2 <= bounds[high]
    for name, agent in yard["agents"].items():
        assert agent["cameras"] == ([] if name in ("robot-04", "robot-05") else ["front"])
        assert agent["sensors"] == (["overlay"] if name.startswith("drone-") else ["lidar", "overlay"])
        x, y, z = agent["home"]
        lane = yard["lanes"][agent["lane"]]
        left, top, right, bottom = lane["rect"]
        r = lane["radius"]
        assert 0 < 2 * r <= min(right - left, bottom - top)
        assert bounds["minX"] < left < right < bounds["maxX"]
        assert bounds["minZ"] < top < bottom < bounds["maxZ"]
        assert left + r <= x <= right - r and z in (top, bottom), "home off lane"
        assert bounds["floor"] < y < bounds["ceiling"]

def check_scene_contract() -> None:
    scene = (ROOT / "fleet_simulator.gd").read_text()
    assert "Engine.physics_ticks_per_second = SIM_HZ" in scene
    assert "FLEET_BRIDGE_SOCKET" in scene and "bridge.sock" in scene
    assert "const SIM_HZ := 30" in scene
    for token in ("pose", "timestamp_us", "cmd_seq", "park", "respawn", "release", "FleetBridge", "UPDATE_DISABLED"):
        assert token in scene, f"missing contract feature {token}"
    assert '"%s/front" % agent["id"]' in scene, "bridge streams must use the worker's {agent}/front names"
    assert (ROOT / "project.godot").read_text().count("30") >= 1

def main() -> int:
    check_assets()
    check_layout()
    check_scene_contract()
    print("Fleet offline contract checks passed")
    return 0

if __name__ == "__main__": raise SystemExit(main())
