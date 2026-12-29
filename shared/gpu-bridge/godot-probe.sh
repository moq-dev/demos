#!/usr/bin/env bash
set -euo pipefail

# Run the checked-in probe through a headless Wayland compositor. Set GODOT_BIN
# and WESTON_BIN when using pinned binaries from a Nix profile or container.
root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
godot=${GODOT_BIN:-godot}
weston=${WESTON_BIN:-weston}
runtime=$(mktemp -d)
socket=fleet-bridge-probe-$$
weston_pid=''
cleanup() {
    if [[ -n "$weston_pid" ]]; then
        kill "$weston_pid" 2>/dev/null || true
        wait "$weston_pid" 2>/dev/null || true
    fi
    rm -rf "$runtime"
}
trap cleanup EXIT

export XDG_RUNTIME_DIR="$runtime"
export WAYLAND_DISPLAY="$socket"
"$weston" --backend=headless --renderer=pixman --socket="$socket" --no-config --idle-time=0 >/dev/null 2>&1 &
weston_pid=$!
for _ in {1..100}; do
    [[ -S "$runtime/$socket" ]] && break
    sleep 0.05
done
[[ -S "$runtime/$socket" ]] || { echo "weston did not create $runtime/$socket" >&2; exit 1; }

timeout 20s "$godot" \
    --display-driver wayland \
    --rendering-method forward_plus \
    --rendering-driver vulkan \
    --audio-driver Dummy \
    --disable-vsync \
    --max-fps 30 \
    --path "$root/godot-probe"
