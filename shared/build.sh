#!/usr/bin/env bash
set -euo pipefail
source shared/jobs.sh

run_group sites bun run --cwd sites build
for pkg in boy/web carla/web fleet/web stage/web hang/app voice gallery; do
    run_job "$pkg" bun run --cwd "$pkg" build
done
finish_jobs
