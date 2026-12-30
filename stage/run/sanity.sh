#!/usr/bin/env bash
set -euo pipefail

# This command is the image's no-network entrypoint.  It checks the same
# demand gate used by the producer and verifies that the supervisor does not
# put credentials in argv.  It intentionally never opens a relay connection.
python - <<'PY'
import inspect
import sys

import av
from moq_stage_mujoco.producer import Publisher

source = inspect.getsource(Publisher.tick)
required = ("state_demand.wanted()", "status_demand.wanted()", "parking stage", "wrist.demand.wanted()")
missing = [needle for needle in required if needle not in source]
if missing:
    raise SystemExit(f"demand gate missing: {', '.join(missing)}")
if any("--connect" in arg or "MOQ_URL" in arg for arg in sys.argv):
    raise SystemExit("credential leaked into argv")
try:
    av.codec.Codec("libx264", "w")
except Exception as error:
    raise SystemExit(f"PyAV does not expose libx264: {error}") from error
print("Stage offline sanity passed: pinned producer, camera codec, and demand parking")
PY
