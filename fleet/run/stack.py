"""One fleet appliance: a headless compositor, the simulator and its worker.

`nix run .#fleet` provides every program through the environment.
"""

import asyncio
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from contextlib import AsyncExitStack, asynccontextmanager
from pathlib import Path

VENDORS = {"nvenc": "0x10de", "vulkan": "0x1002"}
# A worker that lost its relay waits this long before the next attempt.
RESTART = 2


def log(message):
    print(f"fleet: {message}", file=sys.stderr, flush=True)


@asynccontextmanager
async def child(name, *args, **kwargs):
    """Run a process for as long as the block, and only ever signal that process."""
    process = await asyncio.create_subprocess_exec(*map(str, args), **kwargs)
    log(f"{name} started, pid {process.pid}")
    try:
        yield process
    finally:
        if process.returncode is None:
            process.terminate()
            try:
                await asyncio.wait_for(process.wait(), 10)
            except TimeoutError:
                log(f"{name} ignored SIGTERM")
                process.kill()
                await process.wait()


async def appears(path, process, name):
    for _ in range(1200):
        if path.exists():
            return
        if process.returncode is not None:
            break
        await asyncio.sleep(0.05)
    raise RuntimeError(f"{name} did not create {path}")


def weston_diagnostics(path):
    def report(kind, error, traceback):
        if isinstance(error, Exception) and path.is_file():
            log(path.read_text(errors="replace"))

    return report


def gpu(backend, env):
    """Select Godot's discrete GPU and keep the names for acceptance reports."""
    # vulkaninfo fails outright on a display it cannot reach.
    env = {
        key: value
        for key, value in env.items()
        if key not in ("DISPLAY", "WAYLAND_DISPLAY")
    }
    text = subprocess.run(
        ["vulkaninfo", "--summary"], env=env, capture_output=True, text=True, check=True
    ).stdout
    for index, block in re.findall(r"^GPU(\d+):\n((?:\t.*\n?)+)", text, re.MULTILINE):
        fields = dict(re.findall(r"^\t(\w+)\s*= (.*)$", block, re.MULTILINE))
        if fields["vendorID"] == VENDORS[backend] and fields["deviceType"].endswith(
            "DISCRETE_GPU"
        ):
            return {
                "index": index,
                "deviceName": fields["deviceName"],
                "driverInfo": fields.get("driverInfo", ""),
            }
    raise RuntimeError(f"no discrete GPU for {backend} in vulkaninfo:\n{text}")


class Stack:
    """The running appliance. `env` holds what a test or a probe needs to join it."""

    def __init__(self, runtime, device, env):
        self.runtime = runtime
        self.device = device
        self.env = env
        self.processes = {}
        self.url = None

    @property
    def bridge(self):
        return self.runtime / "bridge.sock"


@asynccontextmanager
async def simulator(relay=False):
    """Start everything but the worker, with a private relay if asked."""
    backend = os.environ["GPU_BRIDGE_BACKEND"]
    async with AsyncExitStack() as stack:
        # Unix socket paths are short, so stay out of a long TMPDIR.
        runtime = Path(tempfile.mkdtemp(prefix="fleet.", dir="/tmp"))
        stack.callback(shutil.rmtree, runtime, ignore_errors=True)
        env = {
            **os.environ,
            "XDG_RUNTIME_DIR": str(runtime),
            "WAYLAND_DISPLAY": "wayland-fleet",
        }
        fleet = Stack(runtime, gpu(backend, env), env)
        log(f"{backend} on {fleet.device['deviceName']}")

        async def start(name, *args, **kwargs):
            process = await stack.enter_async_context(
                child(name, *args, **{"env": env, **kwargs})
            )
            fleet.processes[name] = process
            return process

        # Only Godot's window needs the compositor, and nothing draws in it.
        # Run after terminating Weston and before deleting the runtime directory.
        stack.push(weston_diagnostics(runtime / "weston.log"))
        compositor = await start(
            "weston",
            *(
                "weston",
                "--backend=headless",
                "--renderer=gl",
                # It composites on the CPU, so give it almost nothing to composite.
                "--width=64",
                "--height=64",
                "--no-config",
                "--idle-time=0",
            ),
            *(f"--socket={env['WAYLAND_DISPLAY']}", f"--log={runtime / 'weston.log'}"),
            env={**env, "__EGL_VENDOR_LIBRARY_FILENAMES": os.environ["FLEET_EGL"]},
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        await appears(runtime / env["WAYLAND_DISPLAY"], compositor, "weston")

        if relay:
            address = f"127.0.0.1:{os.environ.get('FLEET_PORT', '4453')}"
            fleet.url = f"http://{address}"
            process = await start(
                "relay",
                *("moq-relay", "--listen", address, "--web-http-listen", address),
                *(
                    "--listen-tls-generate",
                    "localhost",
                    "--auth-public=",
                    "--drain-timeout",
                    "0s",
                ),
                env={**env, "RUST_LOG": "warn"},
            )
            await reachable(f"{fleet.url}/certificate.sha256", process)

        engine = await start(
            "godot",
            *(
                os.environ["FLEET_GODOT"],
                "--display-driver",
                "wayland",
                "--rendering-method",
                "forward_plus",
            ),
            *(
                "--rendering-driver",
                "vulkan",
                "--gpu-index",
                fleet.device["index"],
                "--audio-driver",
                "Dummy",
            ),
            *("--disable-vsync", "--path", os.environ["FLEET_SIM"], "--"),
            *(
                "--sim-socket",
                runtime / "sim.sock",
                "--bridge-socket",
                fleet.bridge,
                "--bridge-backend",
                backend,
            ),
            # A ceiling for a GPU that other work needs too. The default allows every camera.
            *(
                ["--encoder-pairs", pairs]
                if (pairs := os.environ.get("FLEET_ENCODER_PAIRS"))
                else []
            ),
        )
        # The simulator listens last, after registering the cameras.
        await appears(runtime / "sim.sock", engine, "godot")
        if not fleet.bridge.exists():
            raise RuntimeError("Godot started without its GPU bridge")
        yield fleet


async def reachable(url, process):
    for _ in range(200):
        if process.returncode is not None:
            break
        try:
            with await asyncio.to_thread(urllib.request.urlopen, url, timeout=1):
                return
        except OSError:
            await asyncio.sleep(0.05)
    raise RuntimeError(f"nothing answered at {url}")


def worker_env(env, url):
    """Only the supervisor understands MOQ_URL. The worker rejects unknown MOQ_ keys."""
    worker = {**env, "MOQ_CONNECT": url}
    worker.pop("MOQ_URL", None)
    return worker


async def supervise(fleet, url, bridge=None, restart=True):
    """Keep one worker running, since it exits whenever it loses the relay or a socket.

    Its pid is in `worker.pid`. Returns when the simulator, relay or compositor exits.
    """
    pid = fleet.runtime / "worker.pid"
    others = [
        asyncio.create_task(process.wait()) for process in fleet.processes.values()
    ]
    try:
        while True:
            async with child(
                "worker",
                os.environ["FLEET_WORKER"],
                *(
                    "--sim-socket",
                    fleet.runtime / "sim.sock",
                    "--bridge-socket",
                    bridge or fleet.bridge,
                ),
                # Its token does not belong in the process list.
                env=worker_env(fleet.env, url),
            ) as worker:
                fleet.processes["worker"] = worker
                pid.write_text(str(worker.pid))
                exited = asyncio.create_task(worker.wait())
                try:
                    await asyncio.wait(
                        [exited, *others], return_when=asyncio.FIRST_COMPLETED
                    )
                finally:
                    exited.cancel()
            for name, process in fleet.processes.items():
                if name != "worker" and process.returncode is not None:
                    raise RuntimeError(f"{name} exited with {process.returncode}")
            if not restart:
                raise RuntimeError(f"the worker exited with {worker.returncode}")
            log(f"worker exited with {worker.returncode}, restarting in {RESTART} s")
            await asyncio.sleep(RESTART)
    finally:
        for task in others:
            task.cancel()


def run(main):
    """Run `main`, and stop every child on SIGTERM just like on ctrl-c."""
    import signal

    async def wrapped():
        task = asyncio.current_task()
        asyncio.get_running_loop().add_signal_handler(signal.SIGTERM, task.cancel)
        return await main

    try:
        raise SystemExit(asyncio.run(wrapped()))
    except (KeyboardInterrupt, asyncio.CancelledError):
        raise SystemExit(130) from None
    except RuntimeError as error:
        raise SystemExit(f"fleet: {error}") from None


__all__ = ["child", "json", "log", "run", "simulator", "supervise"]
