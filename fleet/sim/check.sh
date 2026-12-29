#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
python3 "$here/tests/contract_test.py"
if [[ -n "${GODOT_BIN:-}" ]]; then
  socket_tmp=$(mktemp -d "${TMPDIR:-/tmp}/fleet-sim-check.XXXXXX")
  trap 'rm -rf "$socket_tmp"' EXIT
  FLEET_SIM_SOCKET="$socket_tmp/sim.sock" "$GODOT_BIN" --headless --path "$here" --script tests/sanity.gd
elif command -v godot >/dev/null 2>&1; then
  socket_tmp=$(mktemp -d "${TMPDIR:-/tmp}/fleet-sim-check.XXXXXX")
  trap 'rm -rf "$socket_tmp"' EXIT
  FLEET_SIM_SOCKET="$socket_tmp/sim.sock" godot --headless --path "$here" --script tests/sanity.gd
else
  echo "Godot binary unavailable; offline fleet checks are complete"
fi
