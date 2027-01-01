#!/usr/bin/env bash
set -euo pipefail
source shared/jobs.sh

# Reserve a slot for the second Vite process when we can also run another app.
if ((JOBS > 2)); then
    run_job sites env JOBS=2 bun run --cwd sites build
    JOBS=$((JOBS - 1))
else
    run_job sites env JOBS=1 bun run --cwd sites build
fi
for pkg in boy/web carla/web world/web pointcloud/web fleet/web stage/web hang/app voice gallery; do
    run_job "$pkg" bun run --cwd "$pkg" build
done
finish_jobs
