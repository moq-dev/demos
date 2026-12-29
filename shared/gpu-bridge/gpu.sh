#!/usr/bin/env bash
# Select a hardware test by PCI display controller. Stale driver libraries
# alone do not count. CARLA_GPU_ROOT prefixes probed paths in the offline test.
set -euo pipefail

root="${CARLA_GPU_ROOT:-}"
gpu=
amd=
shopt -s nullglob
for device in "$root"/sys/bus/pci/devices/*; do
    [[ "$(<"$device/class")" == 0x03* ]] || continue
    case "$(<"$device/vendor")" in
        0x10de) gpu="${device##*/}" ;;
        0x1002) amd="${device##*/}" ;;
    esac
done
shopt -u nullglob

if [[ -z "$gpu" && -z "$amd" ]]; then
    echo "bridge-gpu: skipped, no NVIDIA or AMD GPU on this host" >&2
    exit 0
fi

case "${GPU_BRIDGE_BACKEND:-}" in
    "") [[ -n "$gpu" ]] && GPU_BRIDGE_BACKEND=nvenc || GPU_BRIDGE_BACKEND=vulkan ;;
    nvenc|vulkan) ;;
    *) echo "bridge-gpu: expected GPU_BRIDGE_BACKEND=nvenc or vulkan" >&2; exit 1 ;;
esac
export GPU_BRIDGE_BACKEND
if [[ "$GPU_BRIDGE_BACKEND" == vulkan ]]; then
    [[ -n "$amd" ]] || { echo "bridge-gpu: no AMD GPU" >&2; exit 1; }
    exec "$@"
fi

[[ -n "$gpu" ]] || { echo "bridge-gpu: no NVIDIA GPU" >&2; exit 1; }
if [[ ! -d "$root/proc/driver/nvidia" ]]; then
    echo "bridge-gpu: NVIDIA GPU $gpu has no loaded kernel driver (no /proc/driver/nvidia); install the NVIDIA driver or load the nvidia module" >&2
    exit 1
fi

# NixOS keeps the loader outside the driver's directory, so they are found separately.
driver=
for candidate in "$root/run/opengl-driver/lib" "$root/usr/lib64" "$root/usr/lib/x86_64-linux-gnu" "$root/usr/lib"; do
    if [[ -e "$candidate/libcuda.so.1" && -e "$candidate/libnvidia-encode.so.1" ]]; then
        driver="$candidate"
        break
    fi
done
if [[ -z "$driver" ]]; then
    echo "bridge-gpu: NVIDIA GPU $gpu has no driver libraries with CUDA and NVENC (libcuda.so.1, libnvidia-encode.so.1); install the NVIDIA driver's userspace" >&2
    exit 1
fi

vulkan=
for candidate in "$driver" "$root/run/current-system/sw/lib" "$root/usr/lib64" "$root/usr/lib/x86_64-linux-gnu" "$root/usr/lib"; do
    if [[ -e "$candidate/libvulkan.so.1" ]]; then
        vulkan="$candidate"
        break
    fi
done
if [[ -z "$vulkan" ]]; then
    echo "bridge-gpu: the NVIDIA driver is in $driver but no Vulkan loader (libvulkan.so.1) was found; install one" >&2
    exit 1
fi

LD_LIBRARY_PATH="$driver:$vulkan${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" exec "$@"
