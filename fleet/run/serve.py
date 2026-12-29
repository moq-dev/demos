"""Run the fleet, publishing to a relay until stopped.

With a command, run it against the fleet instead and exit with its status. It finds the relay in
$FLEET_URL and this run's sockets and `worker.pid` in $FLEET_RUNTIME.
"""

import argparse
import asyncio
import os

from stack import child, log, run, simulator, supervise


async def main():
    parser = argparse.ArgumentParser(prog="fleet", description=__doc__)
    # The URL can hold a token, which does not belong in the process list.
    parser.add_argument(
        "--connect",
        default=os.environ.get("MOQ_URL"),
        help="relay URL (default: $MOQ_URL)",
    )
    parser.add_argument(
        "--local",
        action="store_true",
        help="start a private relay on 127.0.0.1:$FLEET_PORT (4453)",
    )
    parser.add_argument("command", nargs="*", help="command to run against the fleet")
    args = parser.parse_args()
    if bool(args.connect) == args.local:
        parser.error("pass one of --connect and --local")

    async with simulator(relay=args.local) as fleet:
        url = fleet.url or args.connect
        worker = asyncio.create_task(supervise(fleet, url))
        try:
            if not args.command:
                log(f"publishing to {url.split('?')[0]}")
                return await worker
            env = {**os.environ, "FLEET_URL": url, "FLEET_RUNTIME": str(fleet.runtime)}
            async with child("command", *args.command, env=env) as command:
                exited = asyncio.create_task(command.wait())
                await asyncio.wait(
                    [exited, worker], return_when=asyncio.FIRST_COMPLETED
                )
                if worker.done():
                    await worker
                return await exited
        finally:
            worker.cancel()
            await asyncio.gather(worker, return_exceptions=True)


run(main())
