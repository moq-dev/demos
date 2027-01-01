#!/usr/bin/env bash
# Called inside the pinned Fleet shell, after gpu.sh has selected the backend.
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z ${GODOT_BIN:-} ]]; then
    GODOT_BIN=$(command -v godot || true)
fi
[[ -n $GODOT_BIN ]] || { echo "godot-probe: GODOT_BIN must name the patched Godot binary" >&2; exit 2; }
runtime=$(mktemp -d /tmp/fleet.XXXXXXXX)
pids=()
cleanup() {
    for pid in "${pids[@]}"; do
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    done
    rm -rf "$runtime"
}
trap cleanup EXIT
export XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY=wayland-fleet FLEET_RUNTIME="$runtime"
export FLEET_SOCKET="$runtime/bridge" FLEET_DONE="$runtime/done"
if [[ -n ${FLEET_EGL:-} ]]; then
    export __EGL_VENDOR_LIBRARY_FILENAMES="$FLEET_EGL"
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
    exit 1
}
wait_for "$runtime/$WAYLAND_DISPLAY" "${pids[0]}" "$runtime/weston.log"
wait_for "$runtime/relay" "${pids[1]}" "$runtime/relay.log"
mkdir -p "$runtime/project/.godot"
cp godot-probe/* "$runtime/project/"
printf 'list=[]\n' >"$runtime/project/.godot/global_script_class_cache.cfg"
# The release engine has no debug messenger. Require the loader to confirm
# insertion and inspect the layer's own diagnostics, including SyncVal.
export VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation
export VK_LAYER_ENABLES=VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT
export VK_KHRONOS_VALIDATION_VALIDATE_SYNC=true
export VK_LOADER_DEBUG=layer
stdbuf -oL "$GODOT_BIN" --display-driver wayland --rendering-method forward_plus --rendering-driver vulkan \
    --audio-driver Dummy --disable-vsync --max-fps 30 --path "$runtime/project" >"$runtime/godot.log" 2>&1 &
game=$!
pids+=("$game")
wait_for "$runtime/ready" "$game" "$runtime/godot.log"
if ! cargo test --locked --test godot -- --ignored --nocapture; then
    cat "$runtime"/{godot,relay}.log >&2
    exit 1
fi
# The worker requests shutdown while still subscribed and waits for EOF.
# A forced kill or a stalled teardown is a failure.
for _ in {1..500}; do
    kill -0 "$game" 2>/dev/null || break
    sleep 0.02
done
if kill -0 "$game" 2>/dev/null || ! wait "$game"; then
    cat "$runtime/godot.log" >&2
    exit 1
fi
unset 'pids[2]'
log="$runtime/godot.log"
if ! grep -q 'Insert instance layer "VK_LAYER_KHRONOS_validation"' "$log" ||
    grep -Eq 'ERROR:|Validation Error|SYNC-HAZARD|VUID-' "$log"; then
    cat "$log" >&2
    exit 1
fi
grep -v '^\[Vulkan Loader\]' "$log"
echo "Godot exited under demand with Vulkan validation and SyncVal enabled"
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
