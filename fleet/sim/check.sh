#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
python3 "$here/tests/contract_test.py"
if [[ -n "${GODOT_BIN:-}" ]]; then
  "$GODOT_BIN" --headless --path "$here" --script tests/sanity.gd
elif command -v godot >/dev/null 2>&1; then
  godot --headless --path "$here" --script tests/sanity.gd
else
  echo "Godot binary unavailable; offline fleet checks are complete"
fi
