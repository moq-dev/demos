#!/usr/bin/env bash
set -euo pipefail

# MOQ_URL is deliberately read from the environment or a root-owned env file.
# Parsing only this assignment avoids executing an env file as shell code and
# keeps the JWT out of the process command line and restart logs.
if [[ -n "${MOQ_ENV_FILE:-}" ]]; then
  [[ -r "$MOQ_ENV_FILE" ]] || { echo "stage-supervisor: unreadable MOQ_ENV_FILE" >&2; exit 64; }
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" || "$line" == \#* ]] && continue
    [[ "$line" == MOQ_URL=* ]] || { echo "stage-supervisor: env file may contain only MOQ_URL" >&2; exit 64; }
    export MOQ_URL="${line#MOQ_URL=}"
  done < "$MOQ_ENV_FILE"
fi
: "${MOQ_URL:?stage-supervisor: set MOQ_URL or MOQ_ENV_FILE}"
[[ "$MOQ_URL" != *$'\n'* && "$MOQ_URL" != *$'\r'* ]] || { echo "stage-supervisor: invalid MOQ_URL" >&2; exit 64; }

delay=1
while :; do
  # The URL is inherited by the producer and never appears in argv.
  if moq-stage-mujoco --camera-video; then
    status=0
  else
    status=$?
  fi
  (( status == 0 )) && exit 0
  echo "stage-supervisor: producer exited with $status, restarting in ${delay}s" >&2
  sleep "$delay"
  (( delay < 60 )) && delay=$((delay * 2))
done
