#!/usr/bin/env bash
set -euo pipefail

demo=$(cd "$(dirname "$0")/../.." && pwd)
env_file="${XDG_CONFIG_HOME:-$HOME/.config}/moq-stage/env"
install -d -m 700 "$(dirname "$env_file")"
created_env=0
if [[ ! -e "$env_file" ]]; then
  cat >"$env_file" <<'EOF'
# Put the demo-project JWT URL here. Never pass it as a command-line argument.
MOQ_URL=https://cdn.kixel.ai/demo?jwt=<token>
EOF
  chmod 600 "$env_file"
  created_env=1
fi

unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
install -d -m 700 "$unit_dir"
sed -e "s|@STAGE_REPO@|$demo|g" -e "s|@ENV_FILE@|$env_file|g" -e "s|@NIX_BIN@|$(command -v nix)|g" \
  "$demo/stage/systemd/stage-mujoco.service" >"$unit_dir/stage-mujoco.service"
systemctl --user daemon-reload
echo "Installed $unit_dir/stage-mujoco.service" >&2
if (( created_env )); then
  echo "Edit $env_file, then run systemctl --user enable --now stage-mujoco.service" >&2
fi
