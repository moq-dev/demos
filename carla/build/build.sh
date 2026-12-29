#!/usr/bin/env bash
# Build the CARLA simulator image moq's CARLA demo needs from source: clean
# CARLA plus rpc-idle-wait.patch and the GPU bridge camera, on the engine plus
# its timeline-semaphore patch, compiled in a rootless Ubuntu 22.04 container,
# with moq's bridge library beside it, overlaid onto the published image. Prints
# the local tag to pin as CARLA_IMAGE.
#
#   build.sh [--force-carla | --bridge-only]
#
# CARLA is compiled only when one of its inputs changed since the last build in
# this workspace, so a change to the bridge library alone skips it.
# --force-carla: compile it regardless, its dependencies from scratch.
# --bridge-only: fail, before building anything, if it needs compiling.
#
# Needs the Epic-gated CarlaUnreal/UnrealEngine repo through `gh`, and about
# 60 GB with podman's images; preflight.sh checks both. Re-running resumes:
# sources, the engine's dependency fetch, and every compiled step are kept in
# the workspace, which is deliberately not /tmp.
set -euo pipefail

usage="usage: build.sh [--force-carla | --bridge-only]"
mode=auto
force_carla=
case "${1:-}" in
    --force-carla) mode=force force_carla=1 ;;
    --bridge-only) mode=bridge ;;
esac
[[ "$mode" == auto ]] || shift
if (($# != 0)); then
    echo "$usage" >&2
    exit 1
fi

# carla/build/ holds the patches, plugin, and build scripts; carla/ also holds
# the frozen include/carla_bridge.h. Mount the standalone Rust workspace separately.
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
carla_root="$(cd "$here/.." && pwd)"
work="${CARLA_BUILD:-$HOME/.cache/moq-carla-build}"

carla_rev=294096eb1c38eabf246e4f3a9cdab704e33a7f4c
carla_release=0.9.16
engine_url=https://github.com/CarlaUnreal/UnrealEngine.git
engine_rev=e9d9e60c85f643e10eeb03f42f61554d18dcb30f
builder=localhost/moq-carla-builder:22.04
# The bridge library runs inside the published image, Ubuntu 20.04 with glibc
# 2.31, so it is built on Debian bullseye, which has the same glibc, with the
# image's own toolchain rather than moq's patch-level pin. The slim image is
# enough: the bridge's workspace compiles no C or C++, and it links with gcc.
rust=docker.io/library/rust:1.98.0-slim-bullseye@sha256:1e4acf0228e68cd94b5ab7a5e0b1ab48963ed55117d0f3b785fc117ee32adef8

# The build may share its host with a running simulator. It runs at idle CPU and
# I/O priority, and the memory cap makes an out-of-memory kill land in the build.
limits="$(bash "$here/limits.sh")"
read -r memory ninja_jobs ue_jobs <<<"$limits"

work="$(realpath -m "$work")"
mkdir -p "$work/logs" "$work/home" "$work/bridge/cargo" "$work/out" "$work/stamps"
container="moq-carla-build-$(sha256sum <<<"$work" | cut -c1-12)"
# Cargo sees every checkout at /bridge. Its mtime checks cannot distinguish
# an older edit in another worktree from the sources it already compiled.
checkout="$(sha256sum <<<"$carla_root" | cut -c1-12)"
target="$work/bridge/$checkout/full"
if [[ "$mode" == bridge ]]; then
    target="${CARLA_BRIDGE_TARGET:-$work/bridge/$checkout/bridge-only}"
else
    exec 9>"$work/lock"
    if ! flock -n 9; then
        echo "build: another build is using $work" >&2
        exit 1
    fi
fi
mkdir -p "$target"
target="$(realpath "$target")"
exec 7>"$target/build.lock"
if ! flock -n 7; then
    echo "build: another bridge build is using $target" >&2
    exit 1
fi
bridge_container="moq-carla-bridge-$(sha256sum <<<"$target" | cut -c1-12)"
stage="$(mktemp -d "$work/stage.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT

# Everything the CARLA build reads, and what it leaves in out/ for the image.
carla_inputs="$({
    echo "$carla_rev $carla_release $engine_rev"
    cd "$carla_root"
    find build/builder.Containerfile build/compile.sh build/sources.sh include/carla_bridge.h build/patches build/plugin/MoqBridge \
        -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
} | sha256sum | cut -d' ' -f1)"
carla_stamp="$work/stamps/carla-shipping.sha256"
shipping=(CarlaUE4-Linux-Shipping CarlaUE4-Linux-Shipping.sym OptionalModules.ini CarlaUE4.uproject CarlaTools.uplugin Carla.uplugin)
carla_state() {
    echo "inputs $carla_inputs"
    (cd "$1" && sha256sum "${shipping[@]}")
}

# Only publication and snapshots share this lock. Hash, compile and package
# privately so the full build can publish a new release at any time.
out="$work/out"
if [[ "$mode" == bridge ]]; then
    out="$stage/out"
    mkdir "$out"
    (
        flock -s 8
        if [[ -f "$carla_stamp" ]]; then
            cd "$work/out"
            cp --reflink=auto "${shipping[@]}" "$out/"
            cp "$carla_stamp" "$stage/stamp"
        fi
    ) 8>"$work/shipping.lock"
    carla_stamp="$stage/stamp"
fi
compile_carla=1
if [[ "$mode" != force && -e "$carla_stamp" ]] && carla_state "$out" 2>/dev/null | cmp -s - "$carla_stamp"; then
    compile_carla=
elif [[ "$mode" == bridge ]]; then
    echo "build: --bridge-only, but CARLA's inputs changed since the last build in $work, or it has none" >&2
    exit 1
fi
bash "$here/preflight.sh" "$work" "$engine_url"
echo "build: $memory of memory, $ninja_jobs ninja jobs, $ue_jobs Unreal jobs" >&2

log="$work/logs/compile-$(date -u +%Y%m%dT%H%M%SZ)-${stage##*.}.log"
echo "build: compiling the bridge library, log in $log" >&2
podman run --rm --replace --name "$bridge_container" \
    --userns=keep-id --security-opt label=disable --memory="$memory" \
    -e CARGO_HOME=/work/bridge/cargo -e CARGO_TARGET_DIR=/target \
    -e RUSTUP_TOOLCHAIN=1.98.0 -e CARGO_BUILD_JOBS="$ninja_jobs" \
    -v "$work/bridge/cargo:/work/bridge/cargo" -v "$target:/target" -v "$carla_root/../shared/gpu-bridge:/bridge:ro" -w /bridge \
    "$rust" nice -n 19 ionice -c3 cargo build --locked --release --lib --no-default-features --features nvidia 7>&- 9>&- 2>&1 | tee "$log" >&2
cp "$target/release/libgpu_bridge.so" "$out/libcarla_bridge.so"
exec 7>&-

if [[ -z "$compile_carla" ]]; then
    echo "build: CARLA is unchanged, reusing $work/out" >&2
else
    bash "$here/checkout.sh" "$work/carla" https://github.com/carla-simulator/carla.git "$carla_rev"
    # CARLA names its version after a `ue4/<release>` branch and otherwise after the
    # short hash, which clients refuse as a version mismatch. Local edits survive.
    git -C "$work/carla" checkout -q -B "ue4/$carla_release"
    # Epic-gated: GitHub serves it only to accounts linked to an Epic account.
    bash "$here/checkout.sh" "$work/engine" "$engine_url" "$engine_rev" \
        -c credential.helper= -c 'credential.helper=!gh auth git-credential'

    podman build -q -t "$builder" -f "$here/builder.Containerfile" "$here" >/dev/null

    echo "build: compiling CARLA, log in $log" >&2
    # label=disable: relabeling the workspace for SELinux would walk tens of GB.
    podman run --rm --replace --name "$container" \
        --userns=keep-id --security-opt label=disable --memory="$memory" \
        -e HOME=/work/home -e CARLA_RELEASE="$carla_release" \
        -e FORCE_CARLA="$force_carla" -e NINJA_JOBS="$ninja_jobs" -e UE_JOBS="$ue_jobs" \
        -v "$work:/work" -v "$stage:/work/out" -v "$carla_root:/carla:ro" \
        "$builder" nice -n 19 ionice -c3 bash /carla/build/compile.sh 9>&- 2>&1 | tee -a "$log" >&2
    carla_state "$stage" >"$stage/stamp"
    (
        flock -x 8
        cd "$stage"
        mv "${shipping[@]}" "$out/"
        mv stamp "$carla_stamp"
    ) 8>"$work/shipping.lock"
fi

sha="$(sha256sum "$out/CarlaUE4-Linux-Shipping" | cut -d' ' -f1)"
bridge_sha="$(sha256sum "$out/libcarla_bridge.so" | cut -d' ' -f1)"
tag="localhost/moq-carla:$carla_release-bridge-${sha:0:12}-${bridge_sha:0:12}"
podman build -q -t "$tag" --label "moq.carla.shipping-sha256=$sha" \
    --label "moq.carla.bridge-sha256=$bridge_sha" \
    -f "$here/runtime.Containerfile" "$out" >/dev/null
echo "build: $tag (CarlaUE4-Linux-Shipping sha256 $sha, libcarla_bridge.so sha256 $bridge_sha)" >&2
echo "$tag"
