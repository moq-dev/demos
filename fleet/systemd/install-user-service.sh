#!/usr/bin/env bash
set -euo pipefail
demo="$(cd "$(dirname "$0")/.." && pwd)"
exec "$demo/../shared/python/systemd/install-user-service.sh" "$demo" FLEET fleet-worker.service fleet-container.service <<'EOT'
  MOQ_URL=https://cdn.kixel.ai/demo?jwt=<token>
  FLEET_ENCODER_PAIRS=<n>

The token is a demo-project JWT scoped to publish fleet and subscribe
viewer/fleet. FLEET_ENCODER_PAIRS is optional: it caps how many cameras
encode at once on a GPU that runs anything else.

Run `just fleet headless` first, so the unit does not build the engine as it starts.

The installer includes both alternative publishers. `just fleet service-enable` starts the Nix
unit. After loading `localhost/moq-fleet:latest`, start the container unit with
`systemctl --user enable --now fleet-container.service` instead.
EOT
