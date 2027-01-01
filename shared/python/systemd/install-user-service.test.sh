#!/usr/bin/env bash
# Exercise the real demo installers with isolated user directories and no daemon.
set -euo pipefail
demo="$1"
name="$2"
repo="$(git -C "$demo" rev-parse --show-toplevel)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/bin"
export PATH="$tmp/bin:$PATH" SYSTEMCTL="$tmp/bin/systemctl" LOG="$tmp/reloads"
export XDG_CONFIG_HOME="$tmp/xdg"
prefix="$(tr '[:lower:]' '[:upper:]' <<<"$name")"
export "${prefix}_SYSTEMD_USER_DIR=$tmp/units" "${prefix}_CONFIG_DIR=$tmp/config"
cat >"$SYSTEMCTL" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$LOG"
EOF
nix_bin="$tmp/bin/nix"
printf '#!/usr/bin/env bash\nexit 1\n' >"$nix_bin"
chmod +x "$SYSTEMCTL" "$nix_bin"

space="$tmp/repo space"
git init -q "$space"
copy="$space/${demo#"$repo"/}"
mkdir -p "$copy" "$space/shared/python"
cp -R "$demo/systemd" "$copy/"
cp -R "$repo/shared/python/systemd" "$space/shared/python/"
if "$copy/systemd/install-user-service.sh" >/dev/null 2>&1; then
    echo "installer accepted a repository path that breaks unit syntax" >&2
    exit 1
fi

reject() {
    local message="$1"
    shift
    if "$@" </dev/null >"$tmp/output" 2>"$tmp/error"; then
        echo "installer accepted: $*" >&2
        exit 1
    fi
    grep -Fq "$message" "$tmp/error" || { cat "$tmp/error" >&2; exit 1; }
    test ! -e "$tmp/units"
    test ! -e "$tmp/config"
    test ! -e "$LOG"
}

reject "unsupported config path" env "${prefix}_CONFIG_DIR=$tmp/%h" "$demo/systemd/install-user-service.sh"
reject "unsupported config path" env "${prefix}_CONFIG_DIR=$tmp/with space" "$demo/systemd/install-user-service.sh"

installer="$repo/shared/python/systemd/install-user-service.sh"
fixture="$tmp/demo"
git init -q "$fixture"
mkdir "$fixture/systemd"
echo 'EnvironmentFile=@ENV_FILE@' >"$fixture/systemd/ok.service"
echo 'EnvironmentFile=@UNKNOWN@' >"$fixture/systemd/bad.service"
touch "$fixture/evil.service"
reject "Usage:" "$installer"
reject "Usage:" "$installer" "$fixture" "$prefix"
reject "Usage:" "$installer" "$fixture" lowercase ok.service
reject "Usage:" "$installer" "$fixture" BAD-PREFIX ok.service
reject "invalid or missing unit" "$installer" "$fixture" "$prefix" ../evil.service
reject "invalid or missing unit" "$installer" "$fixture" "$prefix" ok.service missing.service
reject "unexpanded placeholder @UNKNOWN@" "$installer" "$fixture" "$prefix" ok.service bad.service

env_file="$tmp/config/$name.env"
"$demo/systemd/install-user-service.sh" >"$tmp/instructions"
grep -Fxq "Before starting, write these settings to $env_file" "$tmp/instructions"
test "$(cat "$LOG")" = '--user daemon-reload'
test "$(stat -c %a "$tmp/units")" = 700
test "$(stat -c %a "$tmp/config")" = 700
for template in "$demo"/systemd/*.service; do
    unit="$tmp/units/${template##*/}"
    test "$(stat -c %a "$unit")" = 600
    grep -Fxq "Environment=${prefix}_REPO=$repo" "$unit"
    if grep -Eq '@[A-Z0-9_]+@' "$unit"; then
        echo "installed unit retained a placeholder" >&2
        exit 1
    fi
done

root="\${${prefix}_REPO}"
command="$nix_bin develop --accept-flake-config $root --command just --justfile $root/justfile $name"
if [[ "$name" == carla ]]; then
    grep -Fq 'viewer/carla' "$tmp/instructions"
    sim="$tmp/units/carla-sim.service"
    worker="$tmp/units/carla-worker.service"
    grep -Fxq "ExecStart=$command server" "$sim"
    grep -Fxq "EnvironmentFile=-$env_file" "$sim"
    grep -Fxq "Environment=\"CARLA_CONFIG_DIR=$tmp/config\"" "$sim"
    grep -Fxq "Environment=\"CARLA_CONFIG_DIR=$tmp/config\"" "$worker"
    # Parking is best-effort, but the worker must wait for the RPC port.
    wait_port="$command wait-port 127.0.0.1 2000 600"
    grep -Fxq "ExecStartPre=$wait_port" "$worker"
    grep -Fxq "ExecStartPost=-$wait_port" "$sim"
    grep -Fxq "ExecStartPost=-$command park" "$sim"
    if grep -E '^ExecStartPost=[^-]' "$sim"; then
        exit 1
    fi
    grep -Fxq "ExecStart=$command worker" "$worker"
else
    worker="$tmp/units/${name}-worker.service"
    grep -Fxq "ExecStart=$nix_bin run --accept-flake-config $root#fleet" "$worker"
fi
grep -Fxq "EnvironmentFile=$env_file" "$worker"

if command -v systemd-analyze >/dev/null; then
    systemd-analyze verify "$tmp/units/"*.service
fi

unset "${prefix}_CONFIG_DIR"
env_file="$XDG_CONFIG_HOME/moq/$name.env"
"$demo/systemd/install-user-service.sh" >"$tmp/instructions"
grep -Fxq "Before starting, write these settings to $env_file" "$tmp/instructions"
grep -Fxq "EnvironmentFile=$env_file" "$worker"

"$installer" "$fixture" "$prefix" ok.service </dev/null >"$tmp/generic"
if grep -Fq 'viewer/' "$tmp/generic"; then
    echo "shared installer printed demo-specific token instructions" >&2
    exit 1
fi
