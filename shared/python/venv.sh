#!/usr/bin/env bash
#
# Create (or refresh) a demo worker's virtualenv.
#
# Python 3.12: CARLA 0.9.16 ships wheels up to cp312.
# Installs the worker and its dependencies (including published moq-rs from PyPI).
set -euo pipefail

demo="$(cd "$1" && pwd)"
venv="$demo/.venv"

# The devshell exports a PYTHONPATH into its own Python's site-packages. A venv
# does not override it, so a 3.12 interpreter would import packages built for
# another version and fail somewhere unrelated. python.sh does the same.
export PYTHONPATH=

# The dev shell limits uv to its own Python, which is newer than 3.12.
UV_PYTHON_PREFERENCE=managed uv venv --allow-existing --python 3.12 "$venv"

# Install the worker and its dependencies (including moq-rs from PyPI).
uv pip install --python "$venv/bin/python" --quiet -e "$demo"

echo "venv: ready at $venv" >&2
