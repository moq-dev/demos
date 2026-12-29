#!/usr/bin/env bash
# Called inside the pinned Fleet shell, after gpu.sh has selected the backend.
set -euo pipefail
cd "$(dirname "$0")"
GODOT_BIN=${GODOT_BIN:-$PWD/../../.tmp/godot-4.7.2/bin/godot.linuxbsd.template_release.x86_64.llvm}
[[ -x $GODOT_BIN ]] || { echo "Run ./fleet/build/build.sh --build in nix develop .#fleet first" >&2; exit 2; }
cargo test --locked --test godot --no-run
runtime=$(mktemp -d /tmp/fleet.XXXXXXXX)
pids=()
cleanup() {
    for ((i=${#pids[@]}-1; i>=0; i--)); do
        pid=${pids[i]}
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    done
    rm -rf "$runtime"
}
trap cleanup EXIT
export XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY=wayland-fleet FLEET_RUNTIME="$runtime"
export FLEET_SOCKET="$runtime/bridge" FLEET_DONE="$runtime/done"
if [[ $GPU_BRIDGE_BACKEND == vulkan ]]; then
    export __EGL_VENDOR_LIBRARY_FILENAMES="${FLEET_EGL:?use nix develop .#fleet}"
    if ! compgen -G '/dev/dri/renderD*' >/dev/null || ! find /dev/dri -name 'renderD*' -writable -print -quit | grep -q .; then
        echo "RADV needs access to a DRM render node in /dev/dri. Check render group membership." >&2
        exit 1
    fi
fi
# Headless Pixman lacks the dma-buf support the Vulkan Wayland surface needs.
weston --backend=headless --renderer=gl --socket="$WAYLAND_DISPLAY" --no-config --idle-time=0 >"$runtime/weston.log" 2>&1 &
pids+=("$!")
moq-relay --listen-unix-bind "$runtime/relay" --auth-public "" >"$runtime/relay.log" 2>&1 &
pids+=("$!")
wait_for() {
    local path=$1 pid=$2 log=$3
    for _ in {1..500}; do
        [[ -e $path ]] && return
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.02
    done
    echo "Failed to create $path" >&2
    cat "$log" >&2
    if [[ $pid == "${game:-}" ]]; then cat "$runtime/weston.log" >&2; fi
    exit 1
}
wait_for "$runtime/$WAYLAND_DISPLAY" "${pids[0]}" "$runtime/weston.log"
wait_for "$runtime/relay" "${pids[1]}" "$runtime/relay.log"
mkdir -p "$runtime/project/.godot"
cp godot-probe/* "$runtime/project/"
printf 'list=[]\n' >"$runtime/project/.godot/global_script_class_cache.cfg"
stdbuf -oL "$GODOT_BIN" --display-driver wayland --rendering-method forward_plus --rendering-driver vulkan \
    --audio-driver Dummy --disable-vsync --max-fps 30 --path "$runtime/project" >"$runtime/godot.log" 2>&1 &
game=$!
pids+=("$game")
wait_for "$runtime/ready" "$game" "$runtime/godot.log"
# A missing publisher, subscriber or IDR must fail the gate even if a pipe stays open.
if ! timeout --kill-after=5 60 cargo test --locked --test godot -- --ignored --nocapture; then
    cat "$runtime"/{godot,relay}.log >&2
    exit 1
fi
touch "$FLEET_DONE"
if ! timeout 10 tail --pid="$game" --sleep-interval=0.1 -f /dev/null || ! wait "$game"; then
    echo "Godot failed to shut down cleanly" >&2
    cat "$runtime/godot.log" >&2
    exit 1
fi
unset 'pids[2]'
cat "$runtime/godot.log"
if grep -q 'ERROR:' "$runtime/godot.log"; then exit 1; fi
for track in sd hd; do
    size=426x240
    if [[ $track == hd ]]; then size=1280x720; fi
    video="$runtime/$track.h264"
    actual=$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=s=x:p=0 "$video")
    [[ $actual == "$size" ]] || { echo "$track: unexpected size $actual" >&2; exit 1; }
    ffmpeg -v error -xerror -i "$video" -vf scale=1:1 -pix_fmt rgb24 -fps_mode passthrough -f rawvideo - |
        python3 -c '
import sys
pixels = sys.stdin.buffer.read()
if len(pixels) != 120 * 3:
    sys.exit(f"expected 120 decoded frames, got {len(pixels) // 3}")
colors = list(zip(*[iter(pixels)] * 3))
if not any(r > 2 * b for r,g,b in colors) or not any(b > 2 * r for r,g,b in colors):
    sys.exit("missing red/blue SubViewport transitions")
'
    echo "$track $size decoded 120 frames with both scene colors"
done
