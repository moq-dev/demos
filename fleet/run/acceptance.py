"""Measure 16 agents and 28 video renditions and 11 LiDAR tracks through a private relay, then print the results.

The same stages run on every host: idle, a ramp until every camera is demanded, and the full
load. With a command, run it during the full load as the browser. It prints one JSON object
holding `agent` and `paints`, a list of [broadcast timestamp in us, Date.now() in ms].
"""

import argparse
import asyncio
import os
import re
import subprocess
import time
from pathlib import Path
from statistics import mean

from stack import child, json, log, run, simulator, supervise

FULL = "full"
STAGES = [
    ("idle", 0, 8),
    ("ramp", 1, 5),
    ("ramp", 2, 5),
    ("ramp", 4, 5),
    ("ramp", 8, 5),
    (FULL, 16, 30),
    ("single", 16, 12),
    ("lidar", 16, 30),
]
TICKS = os.sysconf("SC_CLK_TCK")


class Radeon:
    def __init__(self):
        cards = [
            c
            for c in Path("/sys/class/drm").glob("card?/device")
            if (c / "mem_info_vram_total").exists()
        ]
        self.device = max(
            cards, key=lambda card: int((card / "mem_info_vram_total").read_text())
        )
        self.power = next(self.device.glob("hwmon/hwmon*/power1_average"))

    def sample(self):
        # A suspended card has no load to report, and its counters fail until it resumes.
        if (self.device / "power/runtime_status").read_text().strip() == "suspended":
            return {"gpu": 0, "vram": 0, "watts": 0}
        return {
            "gpu": int((self.device / "gpu_busy_percent").read_text()),
            "vram": int((self.device / "mem_info_vram_used").read_text()) / 2**20,
            "watts": int(self.power.read_text()) / 1e6,
        }


class Nvidia:
    def sample(self):
        query = "--query-gpu=utilization.gpu,memory.used,power.draw,encoder.stats.sessionCount"
        text = subprocess.run(
            ["nvidia-smi", query, "--format=csv,noheader,nounits"],
            capture_output=True,
            text=True,
            check=True,
        )
        gpu, vram, watts, sessions = (float(value) for value in text.stdout.split(","))
        return {"gpu": gpu, "vram": vram, "watts": watts, "sessions": sessions}


def cpu(process):
    """Seconds of CPU a process and all its threads have used."""
    fields = Path(f"/proc/{process.pid}/stat").read_text().rpartition(")")[2].split()
    return (int(fields[11]) + int(fields[12])) / TICKS


async def sample(gpu, processes, until):
    """Average the host over the time until `until` resolves."""
    start, before = (
        time.monotonic(),
        {name: cpu(process) for name, process in processes.items()},
    )
    samples = []
    while not until.done():
        samples.append(await asyncio.to_thread(gpu.sample))
        await asyncio.wait([until], timeout=0.25)
    seconds = time.monotonic() - start
    used = {
        name: 100 * (cpu(process) - before[name]) / seconds
        for name, process in processes.items()
    }
    averages = {key: mean(sample[key] for sample in samples) for key in samples[0]}
    return {
        "cpu": used,
        **averages,
        "vram_max": max(sample["vram"] for sample in samples),
    }


def painted(browser, offsets):
    """Capture to canvas for each picture the browser drew, from its own report."""
    offset = offsets[browser["agent"]]
    delays = sorted(
        paint * 1000 - timestamp - offset for timestamp, paint in browser["paints"]
    )
    if len(delays) < 100:
        raise RuntimeError(f"the browser drew only {len(delays)} pictures")
    at = lambda p: delays[-(-p * len(delays) // 100) - 1] / 1000
    return {"samples": len(delays), "p50": at(50), "p95": at(95), "p99": at(99)}


def check(stage):
    """What must hold on every GPU, whatever its speed."""
    problems = []
    if stage["stage"] == "idle":
        if stage["encoded_unwatched"]:
            problems.append(
                f"{stage['encoded_unwatched']} pictures encoded with nobody watching"
            )
        return problems
    if stage["steps_per_second"] < 29:
        problems.append(f"the simulation ran at {stage['steps_per_second']:.1f} Hz")
    expected = {"single": 1, "lidar": 11}.get(stage["stage"], 0)
    if stage["agents"] == 16 and stage["demanded"] != 28:
        problems.append("expected 14 front cameras")
    if not (
        stage["sensors"]
        == stage["active_sensors"]
        == stage["lidar"]["streams"]
        == expected
    ):
        problems.append(f"expected {expected} active LiDAR tracks")
    if expected and (stage["lidar"]["fps_min"] or 0) < min(15, 30 / expected) * 0.9:
        problems.append("LiDAR sweeps fell behind the round-robin budget")
    for name in ("sd", "hd"):
        granted, video = stage["capacity"][f"{name}_active"], stage[name]
        if video["streams"] != granted:
            problems.append(
                f"{granted} {name} encoders were granted but {video['streams']} streams arrived"
            )
        if video["unmatched"]:
            problems.append(
                f"{video['unmatched']} {name} pictures arrived that the bridge never sent"
            )
        if granted and video["fps_min"] < 28:
            problems.append(f"a {name} stream ran at {video['fps_min']:.1f} fps")
    granted = stage["capacity"]["hd_active"] + stage["capacity"]["sd_active"]
    if stage["capacity"]["degraded"] != (granted < stage["demanded"]):
        problems.append(
            f"{granted} of {stage['demanded']} granted, yet degraded is {stage['capacity']['degraded']}"
        )
    return problems


def table(stages):
    def span(value):
        return (
            "—"
            if value is None
            else f"{value['p50']:.1f} / {value['p95']:.1f} / {value['p99']:.1f}"
        )

    lines = [
        (
            "| Agents | LiDAR | Video tracks | Encoding HD + SD | HD fps | HD interval ms | Capture to encoded ms, HD "
            "| Capture to subscriber ms, HD | CPU sim / worker / relay | GPU | VRAM | Power |"
        ),
        "| ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- | ---: | ---: | ---: |",
    ]
    for stage in stages:
        host = stage["host"]
        used = " / ".join(
            f"{host['cpu'][name]:.0f}%" for name in ("godot", "worker", "relay")
        )
        video, capacity = (
            stage.get("hd", {}),
            stage.get("capacity", {"hd_active": 0, "sd_active": 0}),
        )
        fps = f"{video['fps_mean']:.1f}" if video.get("fps_mean") else "—"
        lines.append(
            f"| {stage['agents']} | {stage.get('sensors', 0)} | {stage.get('demanded', 0)} | {capacity['hd_active']} + {capacity['sd_active']} "
            f"| {fps} | {span(video.get('interval_ms'))} | {span(video.get('encoded_ms'))} "
            f"| {span(video.get('subscriber_ms'))} | {used} "
            f"| {host['gpu']:.0f}% | {host['vram_max']:.0f} MiB | {host['watts']:.0f} W |"
        )
    return "\n".join(lines)


async def main():
    parser = argparse.ArgumentParser(prog="fleet acceptance", description=__doc__)
    parser.add_argument("--json", type=Path, help="also write every measurement here")
    parser.add_argument(
        "browser",
        nargs="*",
        help="command that watches in a browser during the full load",
    )
    args = parser.parse_args()

    gpu = Nvidia() if os.environ["GPU_BRIDGE_BACKEND"] == "nvenc" else Radeon()
    baseline = []
    for _ in range(20):
        baseline.append(gpu.sample())
        await asyncio.sleep(0.1)
    baseline = {key: mean(sample[key] for sample in baseline) for key in baseline[0]}
    log(f"before starting: {baseline}")

    async with simulator(relay=True) as fleet:
        proxy = fleet.runtime / "probe.sock"
        specs = [":".join(map(str, stage)) for stage in STAGES]
        async with child(
            "probe",
            *(os.environ["FLEET_PROBE"], fleet.url, fleet.bridge, proxy, *specs),
            env=fleet.env,
            stdout=asyncio.subprocess.PIPE,
            limit=1 << 24,
        ) as probe:
            while not proxy.exists():
                if probe.returncode is not None:
                    raise RuntimeError("the probe did not start")
                await asyncio.sleep(0.05)
            worker = asyncio.create_task(
                supervise(fleet, fleet.url, proxy, restart=False)
            )
            measuring = asyncio.create_task(measure(fleet, gpu, probe, args.browser))
            try:
                # The worker only ends by failing, so whatever ends first is the outcome.
                await asyncio.wait(
                    [measuring, worker], return_when=asyncio.FIRST_COMPLETED
                )
                stages = await (measuring if measuring.done() else worker)
            finally:
                for task in (measuring, worker):
                    task.cancel()
                await asyncio.gather(measuring, worker, return_exceptions=True)

    result = {
        "gpu": fleet.device["deviceName"],
        "driver": fleet.device["driverInfo"],
        "baseline": baseline,
        "stages": stages,
    }
    if args.json:
        args.json.write_text(json.dumps(result, indent="\t") + "\n")
    print(
        f"\n{result['gpu']}, {result['driver']}. Before starting: {baseline}\n\n{table(stages)}\n"
    )
    for stage in stages:
        if "painted_ms" in stage:
            print(
                "Capture to browser canvas, HD: p50 {p50:.1f}, p95 {p95:.1f}, p99 {p99:.1f} ms".format(
                    **stage["painted_ms"]
                )
            )
    problems = [
        f"{stage['agents']} agents: {problem}"
        for stage in stages
        for problem in check(stage)
    ]
    for problem in problems:
        log(problem)
    print("Fleet acceptance " + ("failed" if problems else "passed"))
    return bool(problems)


async def measure(fleet, gpu, probe, browser):
    async def event():
        line = await probe.stdout.readline()
        if not line:
            raise RuntimeError(f"the probe exited with {await probe.wait()}")
        return json.loads(line)

    stages = []
    for name, _, seconds in STAGES:
        begun = await event()
        assert begun == {"event": "begin", "stage": name}, begun
        ended = asyncio.create_task(event())
        watching = None
        if browser and name in (FULL, "lidar"):
            env = {
                **os.environ,
                "FLEET_URL": fleet.url,
                "FLEET_SECONDS": str(seconds - 12),
            }
            watching = asyncio.create_task(watch(browser, env))
        host = await sample(gpu, fleet.processes, ended)
        stage = {**await ended, "host": host}
        if watching:
            stage["painted_ms"] = painted(await watching, stage["wall_offset_us"])
        stages.append(stage)
        log(f"measured {stage['agents']} agents")
    return stages


async def watch(command, env):
    async with child(
        "browser", *command, env=env, stdout=asyncio.subprocess.PIPE, limit=1 << 24
    ) as browser:
        output = await browser.stdout.read()
        if await browser.wait():
            raise RuntimeError("the browser failed")
        return json.loads(re.search(rb"^\{.*\}$", output, re.MULTILINE)[0])


run(main())
