#!/usr/bin/env python3
"""Offline fleet scene checks that run on hosts without Godot or a GPU."""
from __future__ import annotations
import hashlib
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = {
    "vehicle_cesium_milk_truck.glb": "2e7600185bbcfe771f0a69a82ebc70d214d75380f31d079891548538f8f5aa3a",
    "vehicle_delivery_van.glb": "2ac93dd45938187c38971cf513d10b8fbaff73b6a3ca4114e1485fb69390c076",
    "warehouse_robot.glb": "dcda486a4cf50329e41ab4925bd0274183bd30948b79c5c3172210831ec319d0",
    "quadcopter_drone.glb": "e03db40e6f7b76a999880cd81926f6246fff544e73c693d012ff3faaf6192302",
}

def check_assets() -> None:
    # Source-only checkouts regenerate the compact MIT models on demand. A developer
    # checkout may already have fetched the Cesium model, so validate either layout.
    with tempfile.TemporaryDirectory(prefix="fleet-assets-") as tmp:
        generated = Path(tmp)
        subprocess.run([sys.executable, str(ROOT / "tools" / "gen_assets.py"), str(generated)], check=True)
        for name in ("vehicle_delivery_van.glb", "warehouse_robot.glb", "quadcopter_drone.glb"):
            data = (generated / name).read_bytes()
            assert data[:4] == b"glTF" and data[4:8] == bytes((2, 0, 0, 0)), f"{name} is not a glTF 2.0 binary"
            assert hashlib.sha256(data).hexdigest() == EXPECTED[name], f"{name} generator checksum mismatch"
    fetched = ROOT / "assets" / "vehicle_cesium_milk_truck.glb"
    if fetched.exists():
        data = fetched.read_bytes()
        assert data[:4] == b"glTF" and data[4:8] == bytes((2, 0, 0, 0)), "Cesium model is not a glTF 2.0 binary"
        assert hashlib.sha256(data).hexdigest() == EXPECTED[fetched.name], "Cesium model checksum mismatch"
    fetch_script = (ROOT / "fetch_assets.sh").read_text()
    assert EXPECTED["vehicle_cesium_milk_truck.glb"] in fetch_script, "Cesium download is not checksum pinned"
    manifest = (ROOT / "ASSETS.md").read_text()
    for name in EXPECTED:
        assert name in manifest and "License" in manifest, f"asset manifest missing {name}"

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

def check_unix_adapter() -> None:
    with tempfile.TemporaryDirectory(prefix="fleet-sim-test-") as tmp:
        path = Path(tmp) / "sim.sock"
        helper = subprocess.Popen([sys.executable, str(ROOT / "unix_socket.py"), str(path)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        try:
            deadline = time.monotonic() + 3
            while not path.exists() and time.monotonic() < deadline: time.sleep(0.01)
            assert path.exists(), "AF_UNIX adapter did not bind"
            duplicate = subprocess.run([sys.executable, str(ROOT / "unix_socket.py"), str(path)], capture_output=True, text=True, timeout=2)
            assert duplicate.returncode == 2 and path.exists(), "socket lock did not protect a live simulator"
            client = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            client.settimeout(2)
            client.connect(str(path))
            line = helper.stdout.readline()
            assert json.loads(line)["type"] == "connected"
            client.sendall(b'{"type":"park","active":false}\n')
            line = helper.stdout.readline()
            assert json.loads(line)["type"] == "park" 
            helper.stdin.write('{"type":"pose","seq":1}\n')
            helper.stdin.flush()
            assert client.recv(4096) == b'{"type":"pose","seq":1}\n'
            client.close()
        finally:
            helper.terminate()
            helper.wait(timeout=3)

def main() -> int:
    check_assets(); check_scene_contract(); check_unix_adapter()
    print("Fleet offline contract checks passed")
    return 0

if __name__ == "__main__": raise SystemExit(main())
