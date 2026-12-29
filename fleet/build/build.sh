#!/usr/bin/env bash
# Build the probe template from the fixed-output Godot release in .#fleet.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
case ${1:-} in
    --check-only) exec "$here/preflight.test.sh" ;;
    --build) ;;
    *) echo "usage: build.sh --check-only | --build (inside nix develop .#fleet)" >&2; exit 2 ;;
esac
: "${FLEET_GODOT_ARCHIVE:?run inside nix develop .#fleet}"
"$here/preflight.test.sh"
mkdir -p "$root/.tmp"
source_dir=$(mktemp -d "$root/.tmp/fleet-build.XXXXXXXX")
trap 'rm -rf "$source_dir"' EXIT
tar -xJf "$FLEET_GODOT_ARCHIVE" --strip-components=1 -C "$source_dir"
[[ $(<"$source_dir/.git/HEAD") == ed1daf0bf001b61586d9930840f2f1394092c079 ]] || {
    echo "Expected the Godot 4.7.2 release commit" >&2
    exit 1
}
# Zero-context diff against this exact archive. Do not search for similar code.
patch -d "$source_dir" --batch --fuzz=0 -p1 < "$here/patches/godot-4.7.2-vulkan-bridge.patch"

bridge="$root/shared/gpu-bridge"
cargo build --manifest-path "$bridge/Cargo.toml" --target-dir "$bridge/target" --locked --release --lib
module="$source_dir/modules/fleet_bridge"
mkdir -p "$module/include" "$module/lib"
cp "$here/module/"*.cpp "$here/module/"*.h "$here/module/SCsub" "$here/module/config.py" "$module/"
cp "$bridge/include/gpu_bridge.h" "$module/include/"
cp "$bridge/target/release/libgpu_bridge.a" "$module/lib/"

jobs=${FLEET_BUILD_JOBS:-$(nproc)}
scons -C "$source_dir" "-j$jobs" \
    platform=linuxbsd target=template_release optimize=none use_llvm=yes linker=lld lto=none \
    debug_symbols=no modules_enabled_by_default=no module_fleet_bridge_enabled=yes \
    module_gdscript_enabled=yes module_glslang_enabled=yes module_text_server_fb_enabled=yes \
    x11=no wayland=yes opengl3=no vulkan=yes disable_path_overrides=no accesskit=no \
    dbus=no fontconfig=no alsa=no \
    pulseaudio=no speechd=no udev=no sdl=no
install -m755 "$source_dir"/bin/godot.linuxbsd.template_release.*.llvm "$root/.tmp/fleet-godot"
