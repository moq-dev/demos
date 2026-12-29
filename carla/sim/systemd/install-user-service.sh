#!/usr/bin/env bash
set -euo pipefail
demo="$(cd "$(dirname "$0")/.." && pwd)"
exec "$demo/../../shared/python/systemd/install-user-service.sh" "$demo" CARLA carla-sim.service carla-worker.service <<'EOF'
  MOQ_URL=https://cdn.kixel.ai/demo?jwt=<token>
  CARLA_IMAGE=localhost/moq-carla:<tag printed by carla/build/build.sh>

The token is a demo-project JWT scoped to publish carla and subscribe
viewer/carla. For local development, MOQ_URL=http://localhost:4443 needs
no token.
EOF
