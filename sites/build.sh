#!/usr/bin/env bash
set -euo pipefail
source ../shared/jobs.sh

run_job pub vite build pub --mode "$1"
run_job watch vite build watch --mode "$1"
if ! wait_all_jobs; then
    finish_jobs
fi
run_job headers bun lib/headers.ts "$1" pub/dist watch/dist
finish_jobs
