#!/usr/bin/env bash
set -euo pipefail
demo="$(cd "$(dirname "$0")/.." && pwd)"
exec "$demo/../shared/python/systemd/install-user-service.sh" "$demo" FLEET fleet-worker.service fleet-container.service <<'EOT'
  MOQ_URL=https://cdn.kixel.ai/demo?jwt=<token>
  FLEET_ENCODER_PAIRS=<n>

The token is a demo-project JWT scoped to publish fleet and subscribe
viewer/fleet. Set FLEET_ENCODER_PAIRS to the HD and SD session limit per
rendition (default one pair per agent). Keep 2 on the shared NVIDIA host.

Run `nix build --accept-flake-config --no-link .#fleet` first to prebuild the engine and worker.
Reinstall after a unit change. The installer reloads systemd and preserves the env file.

The installer includes both alternative publishers. `just fleet service-enable` starts the Nix
unit. After loading `localhost/moq-fleet:latest`, start the container unit with
`systemctl --user enable --now fleet-container.service` instead.
EOT
