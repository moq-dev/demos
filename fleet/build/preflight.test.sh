#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
module="$here/module/fleet_bridge.cpp"
header="$here/module/godot_gpu_bridge_module.h"
patch="$here/patches/godot-4.7.2-vulkan-bridge.patch"
fail() { echo "fleet bridge preflight: $*" >&2; exit 1; }
[[ -s $module && -s $header && -s $patch ]] || fail "module and patch are required"
grep -q '#include "gpu_bridge.h"' "$header" || fail "module does not include the shared v2 ABI"
! grep -R -n -E 'carla_bridge|fleet_bridge\.h|@moq/' "$here/module" || fail "module reintroduced a private bridge ABI"
! grep -R -n -E 'get_image[[:space:]]*\(|staging' "$here/module" || fail "CPU readback appeared on the capture path"
for symbol in gpu_bridge_open gpu_bridge_source_open gpu_bridge_source_wanted gpu_bridge_source_acquire gpu_bridge_source_submit gpu_bridge_source_cancel gpu_bridge_source_close gpu_bridge_close; do
    grep -q "$symbol" "$module" || fail "module does not use $symbol"
done
for token in VK_KHR_EXTERNAL_MEMORY_FD_EXTENSION_NAME VK_KHR_EXTERNAL_SEMAPHORE_FD_EXTENSION_NAME VK_KHR_TIMELINE_SEMAPHORE_EXTENSION_NAME VK_QUEUE_FAMILY_EXTERNAL VK_IMAGE_USAGE_TRANSFER_SRC_BIT VK_IMAGE_USAGE_TRANSFER_DST_BIT VK_IMAGE_LAYOUT_GENERAL; do
    grep -q "$token" "$module" "$patch" || fail "missing Vulkan contract token $token"
done
for token in 'VkExternalMemoryImageCreateInfo' 'VkExportMemoryAllocateInfo' 'VkExportSemaphoreCreateInfo' 'VK_SEMAPHORE_TYPE_TIMELINE' 'vkCmdCopyImage' 'vkCmdPipelineBarrier2'; do
    grep -q "$token" "$module" || fail "missing $token"
done
# Compile the engine-independent module against the public Vulkan headers and
# shared ABI. This catches layout drift without requiring a Godot checkout.
if command -v clang++ >/dev/null 2>&1; then
    vulkan_include=${VULKAN_HEADERS:-}
    if [[ -z $vulkan_include && -f /usr/include/vulkan/vulkan.h ]]; then vulkan_include=/usr/include; fi
    if [[ -z $vulkan_include && -d /nix/store ]]; then
        header=$(find /nix/store -path '*/include/vulkan/vulkan.h' -print -quit 2>/dev/null || true)
        [[ -z $header ]] || vulkan_include=${header%/vulkan/vulkan.h}
    fi
    if [[ -n $vulkan_include ]]; then
        clang++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-command-line-argument -Wno-missing-field-initializers -fsyntax-only \
            -I"$vulkan_include" -I"$here/../../shared/gpu-bridge/include" -I"$here/module" "$module"
    else
        echo "fleet bridge preflight: Vulkan headers unavailable, syntax compile skipped" >&2
    fi
fi
grep -q '^diff --git a/' "$patch" || fail "patch is not a unified diff"
[[ $(grep -c '^diff --git a/' "$patch") -ge 3 ]] || fail "patch must cover renderer usage, device features, and queue boundary"
echo "fleet bridge preflight: ok"
