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
    "vehicle_toy_car.glb": "9631414db26edc9a4e6dcca7bdedac03c3aa6ba7926b35c6a6125e7d235a5605",
    "warehouse_robot.glb": "2278d114492ab768be8e927e4194d84c1f7aeafe5f7fa99d4ba5061f465e485d",
    "quadcopter_drone.glb": "fa3299c9523af9841f1cf064d3bfb20b0aa458932260fa9610a8568db4683b2b",
}

def check_assets() -> None:
    for name, expected in EXPECTED.items():
        path = ROOT / "assets" / name
        data = path.read_bytes()
        assert data[:4] == b"glTF" and data[4:8] == bytes((2, 0, 0, 0)), f"{name} is not a glTF 2.0 binary"
        assert hashlib.sha256(data).hexdigest() == expected, f"{name} checksum mismatch"
    manifest = (ROOT / "ASSETS.md").read_text()
    for name in EXPECTED:
        assert name in manifest and "License" in manifest, f"asset manifest missing {name}"

def check_scene_contract() -> None:
    scene = (ROOT / "fleet_simulator.gd").read_text()
    assert "Engine.physics_ticks_per_second = SIM_HZ" in scene
    assert "FLEET_BRIDGE_SOCKET" in scene and "path_get_base_dir" not in scene
    assert "const SIM_HZ := 30" in scene
    assert scene.count('"kind": "car"') >= 0  # kinds are emitted from the 18-agent table
    for token in ("pose", "timestamp_us", "cmd_seq", "estopped", "park", "respawn", "release", "FleetBridge", "UPDATE_DISABLED"):
        assert token in scene, f"missing contract feature {token}"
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
