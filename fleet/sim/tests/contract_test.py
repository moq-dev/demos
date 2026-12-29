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
    loaded = set(re.findall(r'res://assets/([^"]+)', (ROOT / "fleet_simulator.gd").read_text()))
    assert loaded == assets.keys(), f"the scene loads {sorted(loaded)}"

def check_scene_contract() -> None:
    scene = (ROOT / "fleet_simulator.gd").read_text()
    assert "Engine.physics_ticks_per_second = SIM_HZ" in scene
    assert "FLEET_BRIDGE_SOCKET" in scene and "bridge.sock" in scene
    assert "const SIM_HZ := 30" in scene
    assert scene.count('_spawn_agent("car-') >= 1
    assert scene.count('_spawn_agent("robot-') >= 1
    assert scene.count('_spawn_agent("drone-') >= 1
    for token in ("pose", "timestamp_us", "cmd_seq", "estopped", "park", "respawn", "release", "FleetBridge", "UPDATE_DISABLED"):
        assert token in scene, f"missing contract feature {token}"
    assert '"%s/front" % agent["id"]' in scene, "bridge streams must use the worker's {agent}/front names"
    assert scene.count("_spawn_agent(") >= 4, "agent families are not explicitly constructed"
    assert (ROOT / "project.godot").read_text().count("30") >= 1

def main() -> int:
    check_assets(); check_scene_contract()
    print("Fleet offline contract checks passed")
    return 0

if __name__ == "__main__": raise SystemExit(main())
