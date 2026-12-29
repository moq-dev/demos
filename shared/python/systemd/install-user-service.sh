#!/usr/bin/env bash
# Install the demo's user units and print its settings from stdin.
set -euo pipefail

if [[ $# -lt 3 || -z "$1" || ! "$2" =~ ^[A-Z][A-Z0-9_]*$ ]]; then
    echo "Usage: install-user-service.sh <demo-dir> <UPPERCASE_PREFIX> <unit.service>..." >&2
    exit 2
fi

demo="$1"
prefix="$2"
shift 2
for unit in "$@"; do
    if [[ ! "$unit" =~ ^[A-Za-z0-9._@-]+\.service$ || "$unit" == *..* || ! -f "$demo/systemd/$unit" ]]; then
        echo "service install: invalid or missing unit: $unit" >&2
        exit 1
    fi
done

name="$(tr '[:upper:]' '[:lower:]' <<<"$prefix")"
repo="$(git -C "$demo" rev-parse --show-toplevel)"
units_var="${prefix}_SYSTEMD_USER_DIR"
config_var="${prefix}_CONFIG_DIR"
unit_dir="${!units_var:-${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user}"
env_dir="${!config_var:-${XDG_CONFIG_HOME:-$HOME/.config}/moq}"
env_file="$env_dir/$name.env"
systemctl_bin="${SYSTEMCTL:-systemctl}"

# EnvironmentFile requires an absolute path and expands specifiers and globs.
if [[ ! "$env_dir" =~ ^/[A-Za-z0-9._/@+-]+$ ]]; then
    echo "service install: unsupported config path: $env_dir" >&2
    exit 1
fi
if [[ ! "$repo" =~ ^/[A-Za-z0-9._/-]+$ ]]; then
    echo "service install: unsupported repository path: $repo" >&2
    exit 1
fi
nix_bin="$(command -v nix)" || {
    echo "service install: nix is not available in PATH" >&2
    exit 1
}
if [[ ! "$nix_bin" =~ ^/[A-Za-z0-9._/-]+$ ]]; then
    echo "service install: unsupported nix path: $nix_bin" >&2
    exit 1
fi

# Validate the whole batch before touching the user's directories.
declare -A rendered
for unit in "$@"; do
    template="$(<"$demo/systemd/$unit")"
    template="${template//@${prefix}_REPO@/$repo}"
    template="${template//@NIX_BIN@/$nix_bin}"
    template="${template//@ENV_DIR@/$env_dir}"
    template="${template//@ENV_FILE@/$env_file}"
    if [[ "$template" =~ @[A-Z0-9_]+@ ]]; then
        echo "service install: unexpanded placeholder ${BASH_REMATCH[0]} in $unit" >&2
        exit 1
    fi
    rendered["$unit"]="$template"
done

# Stage on the destination filesystem so each rename is atomic.
install -d -m 0700 -- "$unit_dir" "$env_dir"
stage="$(mktemp -d -- "$unit_dir/.install.XXXXXXXX")"
trap 'rm -rf -- "$stage"' EXIT
for unit in "${!rendered[@]}"; do
    printf '%s\n' "${rendered[$unit]}" >"$stage/$unit"
    chmod 0600 -- "$stage/$unit"
done
for unit in "${!rendered[@]}"; do
    mv -T -- "$stage/$unit" "$unit_dir/$unit"
done

"$systemctl_bin" --user daemon-reload

cat <<EOF
$prefix user services installed from $repo

Before starting, write these settings to $env_file

EOF
cat
cat <<EOF

Then run
  just $name service-enable
EOF
