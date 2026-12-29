#!/usr/bin/env bash
# Offline regression for gpu.sh's GPU detection against a fake host root.
set -euo pipefail
unset GPU_BRIDGE_BACKEND GPU_BRIDGE_REQUIRED GPU_BRIDGE_LOADER FLEET_RADV

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pci() {
    mkdir -p "$tmp/root/sys/bus/pci/devices/$1"
    echo "$2" >"$tmp/root/sys/bus/pci/devices/$1/vendor"
    echo "$3" >"$tmp/root/sys/bus/pci/devices/$1/class"
}

# Runs gpu.sh against the fake root; the command prints the loader path it got.
run() {
    CARLA_GPU_ROOT="$tmp/root" LD_LIBRARY_PATH='' bash "$here/gpu.sh" bash -c 'echo "ran $GPU_BRIDGE_BACKEND $LD_LIBRARY_PATH"' >"$tmp/out" 2>&1
}

expect_skip() {
    run || {
        cat "$tmp/out" >&2
        echo "gpu.sh failed, expected a skip: $1" >&2
        exit 1
    }
    if ! grep -Fq 'skipped, no NVIDIA or AMD GPU' "$tmp/out" || grep -Fq ran "$tmp/out"; then
        cat "$tmp/out" >&2
        echo "gpu.sh did not skip: $1" >&2
        exit 1
    fi
}

expect_error() {
    if run; then
        cat "$tmp/out" >&2
        echo "gpu.sh succeeded, expected an error: $1" >&2
        exit 1
    fi
    grep -Fq "$2" "$tmp/out"
}

# No /sys at all, like a Mac.
mkdir -p "$tmp/root"
expect_skip "no sysfs"
GPU_BRIDGE_REQUIRED=1 expect_error "required GPU" "no NVIDIA or AMD GPU"

# Leftover NVIDIA libraries with only an Intel GPU, plus an NVIDIA
# non-display function (an audio controller), must still skip.
mkdir -p "$tmp/root/usr/lib/x86_64-linux-gnu"
touch "$tmp/root/usr/lib/x86_64-linux-gnu/"{libcuda.so.1,libnvidia-encode.so.1,libvulkan.so.1}
pci 0000:00:02.0 0x8086 0x030000
pci 0000:04:00.1 0x10de 0x040300
expect_skip "stale libraries without an NVIDIA GPU"

pci 0000:04:00.0 0x1002 0x030000
run
grep -Fxq "ran vulkan " "$tmp/out"
GPU_BRIDGE_BACKEND=nvenc expect_error "explicit NVIDIA without a card" "no NVIDIA GPU"
GPU_BRIDGE_BACKEND=other expect_error "unknown backend" "expected GPU_BRIDGE_BACKEND"

mkdir -p "$tmp/root/run/current-system/sw/lib"
touch "$tmp/root/run/current-system/sw/lib/libvulkan.so.1"
run
grep -Fxq "ran vulkan $tmp/root/run/current-system/sw/lib" "$tmp/out"
rm "$tmp/root/run/current-system/sw/lib/libvulkan.so.1"

# An NVIDIA GPU without the kernel driver loaded.
pci 0000:01:00.0 0x10de 0x030000
expect_error "no kernel driver" "no loaded kernel driver"

# The kernel driver without the userspace libraries.
mkdir -p "$tmp/root/proc/driver/nvidia"
rm "$tmp/root/usr/lib/x86_64-linux-gnu/"{libcuda.so.1,libnvidia-encode.so.1}
expect_error "no driver libraries" "no driver libraries"

# The driver without a Vulkan loader.
touch "$tmp/root/usr/lib/x86_64-linux-gnu/"{libcuda.so.1,libnvidia-encode.so.1}
rm "$tmp/root/usr/lib/x86_64-linux-gnu/libvulkan.so.1"
expect_error "no Vulkan loader" "no Vulkan loader"

# A packaged loader stands in for the host's, and wins over it.
mkdir "$tmp/loader"
touch "$tmp/loader/libvulkan.so.1"
GPU_BRIDGE_LOADER="$tmp/loader" run
grep -Fxq "ran nvenc $tmp/root/usr/lib/x86_64-linux-gnu:$tmp/loader" "$tmp/out"
GPU_BRIDGE_LOADER="$tmp/loader" GPU_BRIDGE_BACKEND=vulkan run
grep -Fxq "ran vulkan " "$tmp/out"

# NixOS: the driver and loader live in separate directories.
mkdir -p "$tmp/root/run/opengl-driver/lib" "$tmp/root/run/current-system/sw/lib"
touch "$tmp/root/run/opengl-driver/lib/"{libcuda.so.1,libnvidia-encode.so.1}
touch "$tmp/root/run/current-system/sw/lib/libvulkan.so.1"
run
grep -Fxq "ran nvenc $tmp/root/run/opengl-driver/lib:$tmp/root/run/current-system/sw/lib" "$tmp/out"

printf 'bridge GPU detection test: ok\n'
