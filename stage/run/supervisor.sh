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
stopping=0
signal_status=143
child=0
backoff=0

forward_signal() {
  stopping=1
  signal_status="$1"
  if (( child > 0 )); then
    kill -TERM "$child" 2>/dev/null || true
  fi
  if (( backoff > 0 )); then
    kill -TERM "$backoff" 2>/dev/null || true
  fi
}

trap 'forward_signal 143' TERM
trap 'forward_signal 130' INT

while :; do
  # The URL is inherited by the producer and never appears in argv.
  started=$(date +%s)
  set +e
  moq-stage-mujoco --camera-video &
  child=$!
  wait "$child"
  status=$?
  if (( stopping )); then
    while kill -0 "$child" 2>/dev/null; do
      wait "$child" || true
    done
    child=0
    exit "$signal_status"
  fi
  child=0
  set -e
  (( status == 0 )) && exit 0
  elapsed=$(( $(date +%s) - started ))
  (( elapsed >= 300 )) && delay=1
  echo "stage-supervisor: producer exited with $status, restarting in ${delay}s" >&2
  sleep "$delay" &
  backoff=$!
  set +e
  wait "$backoff"
  set -e
  backoff=0
  (( stopping )) && exit "$signal_status"
  delay=$((delay * 2))
  (( delay > 60 )) && delay=60
done
