"""Supervise the local Stage demo and exercise it with a second MoQ client."""

import argparse
import asyncio
import os
import urllib.error
import urllib.request
from contextlib import AsyncExitStack, asynccontextmanager
from pathlib import Path


@asynccontextmanager
async def child(*args, **kwargs):
    process = await asyncio.create_subprocess_exec(*args, **kwargs)
    try:
        yield process
    finally:
        if process.returncode is None:
            process.terminate()
        await process.wait()


async def expect(stream, prefix):
    while line := await stream.readline():
        text = line.decode().rstrip()
        print(text, flush=True)
        if text.startswith(prefix):
            return text.removeprefix(prefix)
    raise RuntimeError(f"process exited before {prefix!r}")


async def wait_relay(url, relay):
    endpoint = f"{url.rstrip('/')}/certificate.sha256"
    for _ in range(100):
        if relay.returncode is not None:
            raise RuntimeError("local relay exited before becoming ready")
        try:
            await asyncio.to_thread(urllib.request.urlopen, endpoint, timeout=1)
            if relay.returncode is not None:
                raise RuntimeError("local relay exited while becoming ready")
            return
        except (OSError, urllib.error.URLError):
            await asyncio.sleep(0.05)
    raise RuntimeError(f"local relay did not become ready at {endpoint}")


async def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url", nargs="?", help="existing local relay (default starts moq-relay)")
    parser.add_argument("--serve", action="store_true", help="keep publishing instead of testing")
    parser.add_argument("--environment-spz", type=Path)
    parser.add_argument("--video-broadcast")
    args = parser.parse_args()
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
    options = []
    if args.environment_spz:
        options += ["--environment-spz", str(args.environment_spz.resolve())]
    if args.video_broadcast:
        options += ["--video-broadcast", args.video_broadcast]

    async with AsyncExitStack() as stack:
        start = stack.enter_async_context
        url = args.url
        if not url:
            addr = "127.0.0.1:4443"
            url = f"http://{addr}"
            relay = await start(child(
                "moq-relay", "--listen", addr, "--web-http-listen", addr,
                "--listen-tls-generate", "127.0.0.1", "--auth-public", "stage", "--auth-public", "viewer",
            ))
            await wait_relay(url, relay)
        publisher = await start(child(
            target / "moq-stage-godot", "--connect", url, "--socket", "127.0.0.1:0",
            stdout=asyncio.subprocess.PIPE,
        ))
        # The one engine connection must be Godot's. Read the bound port without probing it.
        port = await expect(publisher.stdout, "Engine socket 127.0.0.1:")
        engine = await start(child(
            os.environ.get("GODOT_BIN", "godot"), "--headless", "--path", "stage/godot/project",
            "--", "--engine-port", port, *options, stdout=asyncio.subprocess.PIPE,
        ))
        await expect(engine.stdout, "Stage parked")
        if args.serve:
            async for line in engine.stdout:
                print(line.decode().rstrip(), flush=True)
            return await engine.wait()

        async with asyncio.timeout(30):
            probe = await start(child(target / "examples/stage_probe", url))
            if await probe.wait():
                raise RuntimeError("Stage probe failed")
            await expect(engine.stdout, "Stage active")
            await expect(engine.stdout, "Stage parked")
        print("Stage smoke passed")


if __name__ == "__main__":
    try:
        raise SystemExit(asyncio.run(main()))
    except KeyboardInterrupt:
        pass
