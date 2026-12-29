#!/usr/bin/env bash
set -euo pipefail
source ../shared/jobs.sh

run_job pub vite build pub --mode "$1"
run_job watch vite build watch --mode "$1"
finish_jobs
bun lib/headers.ts "$1" pub/dist watch/dist
