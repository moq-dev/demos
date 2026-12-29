#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
version=${FLEET_GODOT_VERSION:-4.7.2}
readonly pinned_commit=ed1daf0bf001b61586d9930840f2f1394092c079
readonly pinned_sha=a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481
source_commit=${FLEET_GODOT_SOURCE_COMMIT:-$pinned_commit}
source_sha=${FLEET_GODOT_SOURCE_SHA256:-$pinned_sha}
source_dir=${GODOT_SOURCE:-}
bridge_library=${FLEET_GPU_BRIDGE_LIBRARY:-}
check_only=0
build_engine=0
while (($#)); do
    case $1 in
        --check-only) check_only=1; shift ;;
        --godot-version) version=$2; shift 2 ;;
        --source-sha256) source_sha=$2; shift 2 ;;
        --source) source_dir=$2; shift 2 ;;
        --bridge-library) bridge_library=$2; shift 2 ;;
        --build) build_engine=1; shift ;;
        -h|--help) echo "usage: build.sh [--check-only] [--build] [--godot-version VERSION] [--source-sha256 HASH] [--source DIR] [--bridge-library LIBGPU_BRIDGE]"; exit 0 ;;
        *) echo "build.sh: unknown argument $1" >&2; exit 2 ;;
    esac
done
[[ $version == 4.7.2 ]] || { echo "build.sh: only Godot 4.7.2 is pinned" >&2; exit 2; }
[[ $source_commit == "$pinned_commit" ]] || { echo "build.sh: source commit is not the pinned Godot 4.7.2 commit" >&2; exit 2; }
[[ $source_sha == "$pinned_sha" ]] || { echo "build.sh: source archive SHA-256 is not the pinned Godot 4.7.2 hash" >&2; exit 2; }

# Offline contract checks run on every host. They do not need Godot or a GPU.
"$here/preflight.test.sh"
if ((check_only)); then exit 0; fi
[[ -d $source_dir/.git ]] || { echo "build.sh: --source must be a Godot git checkout" >&2; exit 2; }
if [[ -n ${GODOT_SOURCE_ARCHIVE:-} ]]; then
    actual_archive=$(sha256sum "$GODOT_SOURCE_ARCHIVE" | awk '{print $1}')
    [[ $actual_archive == "$source_sha" ]] || {
        echo "build.sh: Godot source archive SHA-256 mismatch" >&2
        exit 2
    }
fi
[[ $(git -C "$source_dir" describe --tags --exact-match 2>/dev/null || true) == "4.7.2-stable" ]] || {
    echo "build.sh: source must be the pinned Godot 4.7.2-stable tag" >&2; exit 2;
}
actual=$(git -C "$source_dir" rev-parse HEAD)
[[ $actual == "$source_commit" ]] || { echo "build.sh: source commit does not match the pinned Godot commit" >&2; exit 2; }

git -C "$source_dir" apply --check "$here/patches/godot-4.7.2-vulkan-bridge.patch"
git -C "$source_dir" apply "$here/patches/godot-4.7.2-vulkan-bridge.patch"
mkdir -p "$source_dir/modules/fleet_bridge"
mkdir -p "$source_dir/modules/fleet_bridge/include"
mkdir -p "$source_dir/modules/fleet_bridge/lib"
cp "$here/module/"*.cpp "$here/module/"*.h "$here/module/SCsub" "$here/module/config.py" "$source_dir/modules/fleet_bridge/"
cp "$here/../../shared/gpu-bridge/include/gpu_bridge.h" "$source_dir/modules/fleet_bridge/include/"
if [[ -n $bridge_library ]]; then
    [[ -f $bridge_library ]] || { echo "build.sh: --bridge-library is not a file" >&2; exit 2; }
    cp "$bridge_library" "$source_dir/modules/fleet_bridge/lib/libgpu_bridge.a"
elif [[ ! -f "$source_dir/modules/fleet_bridge/lib/libgpu_bridge.a" ]]; then
    echo "build.sh: --bridge-library (libgpu_bridge.a) is required for a self-contained Godot link" >&2
    exit 2
fi
cat >&2 <<MSG
fleet bridge: patched Godot $version at $actual
fleet bridge: build-integrated module sources and registration installed under modules/fleet_bridge
MSG
if ((build_engine)); then
    command -v scons >/dev/null || { echo "build.sh: --build requires scons" >&2; exit 2; }
    jobs=${FLEET_BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)}
    scons -C "$source_dir" "-j$jobs" \
        platform=linuxbsd target=template_release optimize=none use_llvm=yes linker=lld lto=none \
        debug_symbols=no modules_enabled_by_default=no module_fleet_bridge_enabled=yes \
        module_gdscript_enabled=yes module_glslang_enabled=yes module_text_server_fb_enabled=yes \
        x11=no wayland=yes opengl3=no vulkan=yes disable_path_overrides=no accesskit=no \
        dbus=no fontconfig=no alsa=no \
        pulseaudio=no speechd=no udev=no sdl=no
fi
