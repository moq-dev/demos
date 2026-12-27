#!/usr/bin/env bash
set -euo pipefail
demo="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=./env.sh
source "$demo/env.sh"
exec "$demo/../../shared/python/python.sh" "$demo" carla "$@"
