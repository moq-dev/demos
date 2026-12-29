#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
module="$here/module/fleet_bridge.cpp"
header="$here/module/godot_gpu_bridge_module.h"
patch="$here/patches/godot-4.7.2-vulkan-bridge.patch"
scsub="$here/module/SCsub"
config="$here/module/config.py"
register="$here/module/register_types.cpp"
register_header="$here/module/register_types.h"
fail() { echo "fleet bridge preflight: $*" >&2; exit 1; }
[[ -s $module && -s $header && -s $patch && -s $scsub && -s $config && -s $register && -s $register_header ]] || fail "module, registration, and patch are required"
grep -q 'gpu_bridge.h' "$header" || fail "module does not include the shared v2 ABI"
! grep -R -n -E 'carla_bridge|fleet_bridge\.h|@moq/' "$here/module" || fail "module reintroduced a private bridge ABI"
! grep -R -n -E 'get_image[[:space:]]*\(|staging' "$here/module" || fail "CPU readback appeared on the capture path"
grep -q 'camera_wanted' "$register" || fail "module does not expose camera demand polling"
for symbol in gpu_bridge_open gpu_bridge_source_open gpu_bridge_source_wanted gpu_bridge_source_acquire gpu_bridge_source_submit gpu_bridge_source_cancel gpu_bridge_source_close gpu_bridge_close; do
    grep -R -q "$symbol" "$here/module" || fail "module does not use $symbol"
done
for token in VK_KHR_EXTERNAL_MEMORY_FD_EXTENSION_NAME VK_KHR_EXTERNAL_SEMAPHORE_FD_EXTENSION_NAME VK_KHR_TIMELINE_SEMAPHORE_EXTENSION_NAME VK_QUEUE_FAMILY_EXTERNAL VK_IMAGE_USAGE_TRANSFER_DST_BIT VK_IMAGE_LAYOUT_GENERAL; do
    grep -q "$token" "$module" "$patch" || fail "missing Vulkan contract token $token"
done
for token in 'VkExternalMemoryImageCreateInfo' 'VkExportMemoryAllocateInfo' 'VkExportSemaphoreCreateInfo' 'VK_SEMAPHORE_TYPE_TIMELINE' 'vkCmdCopyImage' 'vkCmdPipelineBarrier'; do
    grep -q "$token" "$module" || fail "missing $token"
done
# The module is compiled as part of the pinned Godot engine below. This
# offline gate checks the public ABI and Vulkan contract without pretending
# that Godot's private renderer headers are standalone.
grep -q '^diff --git a/' "$patch" || fail "patch is not a unified diff"
[[ $(grep -c '^diff --git a/' "$patch") -ge 3 ]] || fail "patch must cover renderer usage, device features, and queue boundary"
grep -q 'add_source_files' "$scsub" || fail "SCsub does not compile the module sources"
grep -q 'initialize_fleet_bridge_module' "$register" "$register_header" || fail "Godot module lifecycle registration is missing"
grep -q 'modules/register_module_types.h' "$register_header" || fail "Godot module registration header is missing"
grep -q 'ExternalCopy' "$patch" || fail "Godot submission boundary does not carry bridge completion"
grep -q 'VK_IMAGE_LAYOUT_UNDEFINED' "$module" || fail "fresh slots are not transitioned before copy"
grep -q 'bookworm-slim@sha256:' "$here/Containerfile" || fail "container base image is not digest pinned"
grep -q 'ed1daf0bf001b61586d9930840f2f1394092c079' "$here/build.sh" || fail "Godot source commit is not pinned"
grep -q 'a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481' "$here/build.sh" "$here/Containerfile" || fail "Godot source hash is not pinned"
echo "fleet bridge preflight: ok"
