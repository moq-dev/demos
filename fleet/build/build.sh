#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
version=${FLEET_GODOT_VERSION:-4.7.2}
source_sha=${FLEET_GODOT_SOURCE_SHA256:-}
source_dir=${GODOT_SOURCE:-}
check_only=0
while (($#)); do
    case $1 in
        --check-only) check_only=1; shift ;;
        --godot-version) version=$2; shift 2 ;;
        --source-sha256) source_sha=$2; shift 2 ;;
        --source) source_dir=$2; shift 2 ;;
        -h|--help) echo "usage: build.sh [--check-only] [--godot-version VERSION] [--source-sha256 HASH] [--source DIR]"; exit 0 ;;
        *) echo "build.sh: unknown argument $1" >&2; exit 2 ;;
    esac
done
[[ $version == 4.7.2 ]] || { echo "build.sh: only Godot 4.7.2 is pinned" >&2; exit 2; }
[[ -n $source_sha && $source_sha != *REPLACE* ]] || { echo "build.sh: GODOT_SOURCE_SHA256 is required and must be pinned" >&2; exit 2; }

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
[[ $actual == ${GODOT_SOURCE_COMMIT:-$actual} ]] || { echo "build.sh: source commit does not match GODOT_SOURCE_COMMIT" >&2; exit 2; }

git -C "$source_dir" apply --check "$here/patches/godot-4.7.2-vulkan-bridge.patch"
git -C "$source_dir" apply "$here/patches/godot-4.7.2-vulkan-bridge.patch"
mkdir -p "$source_dir/modules/fleet_bridge"
mkdir -p "$source_dir/modules/fleet_bridge/include"
cp "$here/module/godot_gpu_bridge_module.h" "$here/module/fleet_bridge.cpp" "$source_dir/modules/fleet_bridge/"
cp "$here/../../shared/gpu-bridge/include/gpu_bridge.h" "$source_dir/modules/fleet_bridge/include/"
cat >&2 <<MSG
fleet bridge: patched Godot $version at $actual
fleet bridge: module sources installed under modules/fleet_bridge
fleet bridge: build the engine with GODOT_FLEET_GPU_BRIDGE=1 and Vulkan enabled
MSG
