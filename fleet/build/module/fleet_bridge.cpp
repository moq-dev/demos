#include "godot_gpu_bridge_module.h"
#include "servers/rendering/rendering_device.h"

#include <algorithm>
#include <time.h>
#include <unistd.h>

namespace {
constexpr VkImageUsageFlags kSlotUsage = VK_IMAGE_USAGE_TRANSFER_DST_BIT |
        VK_IMAGE_USAGE_SAMPLED_BIT | VK_IMAGE_USAGE_STORAGE_BIT;

bool ok(VkResult result, const char *operation) {
    ERR_FAIL_COND_V_MSG(result != VK_SUCCESS, false, vformat("%s failed (VkResult %d)", operation, int(result)));
    return true;
}

uint32_t memory_type(VkPhysicalDevice physical, uint32_t bits, VkMemoryPropertyFlags required) {
    VkPhysicalDeviceMemoryProperties memory{};
    vkGetPhysicalDeviceMemoryProperties(physical, &memory);
    for (uint32_t index = 0; index < memory.memoryTypeCount; ++index) {
        const auto &type = memory.memoryTypes[index];
        if ((bits & (1u << index)) && (type.propertyFlags & required) == required) return index;
    }
    return UINT32_MAX;
}

bool create_slot(Camera &camera, Camera::Slot &slot, GpuBridgeSlotImport &entry) {
    VkExternalMemoryImageCreateInfo external_image{VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO};
    external_image.handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT;
    VkImageCreateInfo image_info{VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO};
    image_info.pNext = &external_image;
    image_info.imageType = VK_IMAGE_TYPE_2D;
    image_info.format = camera.format;
    image_info.extent = {camera.extent.width, camera.extent.height, 1};
    image_info.mipLevels = 1;
    image_info.arrayLayers = 1;
    image_info.samples = VK_SAMPLE_COUNT_1_BIT;
    image_info.tiling = VK_IMAGE_TILING_OPTIMAL;
    image_info.usage = kSlotUsage;
    image_info.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    image_info.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    if (!ok(vkCreateImage(camera.device, &image_info, nullptr, &slot.image), "vkCreateImage")) return false;

    VkMemoryRequirements requirements{};
    vkGetImageMemoryRequirements(camera.device, slot.image, &requirements);
    uint32_t type = memory_type(camera.physical, requirements.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (type == UINT32_MAX) {
        ERR_PRINT("No device-local memory type can back the exportable slot.");
        return false;
    }
    VkExportMemoryAllocateInfo export_memory{VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO};
    export_memory.handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT;
    VkMemoryDedicatedAllocateInfo dedicated{VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO};
    dedicated.image = slot.image;
    dedicated.pNext = &export_memory;
    VkMemoryAllocateInfo allocation{VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO};
    allocation.pNext = &dedicated;
    allocation.allocationSize = requirements.size;
    allocation.memoryTypeIndex = type;
    if (!ok(vkAllocateMemory(camera.device, &allocation, nullptr, &slot.memory), "vkAllocateMemory")) return false;
    if (!ok(vkBindImageMemory(camera.device, slot.image, slot.memory, 0), "vkBindImageMemory")) return false;

    VkExportSemaphoreCreateInfo export_semaphore{VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO};
    export_semaphore.handleTypes = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT;
    VkSemaphoreTypeCreateInfo timeline_type{VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO};
    timeline_type.semaphoreType = VK_SEMAPHORE_TYPE_TIMELINE;
    timeline_type.initialValue = 0;
    timeline_type.pNext = &export_semaphore;
    VkSemaphoreCreateInfo semaphore{VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO};
    semaphore.pNext = &timeline_type;
    if (!ok(vkCreateSemaphore(camera.device, &semaphore, nullptr, &slot.timeline), "vkCreateSemaphore")) return false;
    entry.memory_type = type;
    entry.allocation_size = requirements.size;
    return true;
}

bool export_slots(Camera &camera, GpuBridgeSlotImport *entries) {
    auto memory_fd = reinterpret_cast<PFN_vkGetMemoryFdKHR>(vkGetDeviceProcAddr(camera.device, "vkGetMemoryFdKHR"));
    auto semaphore_fd = reinterpret_cast<PFN_vkGetSemaphoreFdKHR>(vkGetDeviceProcAddr(camera.device, "vkGetSemaphoreFdKHR"));
    ERR_FAIL_COND_V(!memory_fd || !semaphore_fd, false);
    for (size_t i = 0; i < camera.slots.size(); ++i) {
        auto &slot = camera.slots[i];
        if (!create_slot(camera, slot, entries[i])) return false;

        VkMemoryGetFdInfoKHR mem{VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR};
        mem.memory = slot.memory;
        mem.handleType = VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT;
        if (!ok(memory_fd(camera.device, &mem, &entries[i].memory_fd), "vkGetMemoryFdKHR")) return false;
        VkSemaphoreGetFdInfoKHR sem{VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR};
        sem.semaphore = slot.timeline;
        sem.handleType = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT;
        if (!ok(semaphore_fd(camera.device, &sem, &entries[i].timeline_fd), "vkGetSemaphoreFdKHR")) return false;
    }
    return true;
}
} // namespace

bool Camera::open(GpuBridge *bridge, const String &stream, RID texture) {
    RD *rd = RD::get_singleton();
    ERR_FAIL_COND_V(!rd->texture_is_valid(texture), false);
    const auto desc = rd->texture_get_format(texture);
    ERR_FAIL_COND_V_MSG(!(desc.usage_bits & RD::TEXTURE_USAGE_CAN_COPY_FROM_BIT), false,
            "SubViewport lacks VK_IMAGE_USAGE_TRANSFER_SRC_BIT");
    ERR_FAIL_COND_V(desc.samples != RD::TEXTURE_SAMPLES_1 || desc.array_layers != 1, false);
    target = texture;
    extent = {desc.width, desc.height};
    device = reinterpret_cast<VkDevice>(rd->get_driver_resource(RD::DRIVER_RESOURCE_LOGICAL_DEVICE));
    physical = reinterpret_cast<VkPhysicalDevice>(rd->get_driver_resource(RD::DRIVER_RESOURCE_PHYSICAL_DEVICE));
    family = rd->get_driver_resource(RD::DRIVER_RESOURCE_QUEUE_FAMILY);
    image = reinterpret_cast<VkImage>(rd->get_driver_resource(RD::DRIVER_RESOURCE_TEXTURE, texture));
    format = VkFormat(rd->get_driver_resource(RD::DRIVER_RESOURCE_TEXTURE_DATA_FORMAT, texture));
    ERR_FAIL_COND_V(!device || !physical || !image, false);
    ERR_FAIL_COND_V(format != VK_FORMAT_R8G8B8A8_UNORM && format != VK_FORMAT_B8G8R8A8_UNORM, false);

    CharString name = stream.utf8();
    GpuBridgeSourceConfig config = GPU_BRIDGE_SOURCE_CONFIG_INIT;
    config.stream = name.get_data();
    config.channels = format == VK_FORMAT_R8G8B8A8_UNORM ? GPU_BRIDGE_RGBA : GPU_BRIDGE_BGRA;
    config.width = extent.width;
    config.height = extent.height;
    VkPhysicalDeviceIDProperties ids{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES};
    VkPhysicalDeviceProperties2 properties{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2};
    properties.pNext = &ids;
    vkGetPhysicalDeviceProperties2(physical, &properties);
    std::copy_n(ids.deviceUUID, VK_UUID_SIZE, config.device_uuid);
    std::copy_n(ids.driverUUID, VK_UUID_SIZE, config.driver_uuid);

    std::array<GpuBridgeSlotImport, std::tuple_size_v<decltype(slots)>> entries{};
    for (auto &entry : entries) entry.memory_fd = entry.timeline_fd = -1;
    if (!export_slots(*this, entries.data())) {
        for (auto &entry : entries) {
            if (entry.memory_fd >= 0) close(entry.memory_fd);
            if (entry.timeline_fd >= 0) close(entry.timeline_fd);
        }
        return false;
    }
    source = gpu_bridge_source_open(bridge, &config, entries.data(), entries.size());
    ERR_FAIL_NULL_V_MSG(source, false, String::utf8(gpu_bridge_error()));
    return true;
}

void Camera::fail(String reason) {
    failed = true;
    ERR_PRINT(reason);
    gpu_bridge_source_fail(source, reason.utf8().get_data());
}

void Camera::draw(RID texture) {
    if (failed) return;
    int wanted = gpu_bridge_source_wanted(source);
    if (wanted < 0) return fail(String::utf8(gpu_bridge_error()));
    if (!wanted) return;
    RD *rd = RD::get_singleton();
    if (target != texture || !rd->texture_is_valid(texture)) {
        return fail("SubViewport texture replaced while registered");
    }
    const auto desc = rd->texture_get_format(texture);
    if (desc.width != extent.width || desc.height != extent.height ||
            format != VkFormat(rd->get_driver_resource(RD::DRIVER_RESOURCE_TEXTURE_DATA_FORMAT, texture)) ||
            image != reinterpret_cast<VkImage>(rd->get_driver_resource(RD::DRIVER_RESOURCE_TEXTURE, texture))) {
        return fail("SubViewport changed while registered");
    }
    timespec now{};
    clock_gettime(CLOCK_MONOTONIC, &now);
    capture_us = uint64_t(now.tv_sec) * 1000000 + now.tv_nsec / 1000;
    int acquired = gpu_bridge_source_acquire(source, &lease);
    if (acquired < 0) return fail(String::utf8(gpu_bridge_error()));
    if (!acquired) return;
    ++frame;
    RD::CallbackResource resource{texture, RD::CALLBACK_RESOURCE_TYPE_TEXTURE, RD::CALLBACK_RESOURCE_USAGE_COPY_FROM};
    if (rd->driver_callback_add(record, this, VectorView<RD::CallbackResource>(&resource, 1)) != OK) {
        gpu_bridge_source_cancel(source, &lease);
        fail("Could not schedule SubViewport copy");
    }
}

void Camera::record(RDD *driver, RDD::CommandBufferID id, void *userdata) {
    auto &camera = *static_cast<Camera *>(userdata);
    const auto &lease = camera.lease;
    auto &slot = camera.slots[lease.slot];
    bool fresh = lease.previous == GPU_BRIDGE_SLOT_FRESH;
    auto *vk = static_cast<RenderingDeviceDriverVulkan *>(driver);
    VkCommandBuffer cmd = vk->record_external_copy(id,
            {slot.timeline, fresh ? 0 : lease.wait, lease.ready, userdata, submitted});
    VkImageMemoryBarrier barrier{VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER};
    barrier.image = slot.image;
    barrier.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
    barrier.oldLayout = fresh ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_GENERAL;
    barrier.newLayout = VK_IMAGE_LAYOUT_GENERAL;
    barrier.srcQueueFamilyIndex = fresh ? VK_QUEUE_FAMILY_IGNORED : VK_QUEUE_FAMILY_EXTERNAL;
    barrier.dstQueueFamilyIndex = fresh ? VK_QUEUE_FAMILY_IGNORED : camera.family;
    barrier.dstAccessMask = VK_ACCESS_TRANSFER_WRITE_BIT;
    vkCmdPipelineBarrier(cmd, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT,
            0, 0, nullptr, 0, nullptr, 1, &barrier);

    // COPY_FROM lets Godot track the target's real layout and all later uses.
    VkImageCopy copy{};
    copy.srcSubresource = copy.dstSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.extent = {camera.extent.width, camera.extent.height, 1};
    vkCmdCopyImage(cmd, camera.image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            slot.image, VK_IMAGE_LAYOUT_GENERAL, 1, &copy);
    barrier.oldLayout = VK_IMAGE_LAYOUT_GENERAL;
    barrier.srcQueueFamilyIndex = camera.family;
    barrier.dstQueueFamilyIndex = VK_QUEUE_FAMILY_EXTERNAL;
    barrier.srcAccessMask = VK_ACCESS_TRANSFER_WRITE_BIT;
    barrier.dstAccessMask = 0;
    vkCmdPipelineBarrier(cmd, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
            0, 0, nullptr, 0, nullptr, 1, &barrier);
}

void Camera::submitted(void *userdata, bool success) {
    auto &camera = *static_cast<Camera *>(userdata);
    if (!success) {
        gpu_bridge_source_cancel(camera.source, &camera.lease);
        return camera.fail("Godot failed to submit the capture");
    }
    camera.slots[camera.lease.slot].last_signal = camera.lease.ready;
    if (gpu_bridge_source_submit(camera.source, &camera.lease, camera.frame, camera.capture_us) != 0) {
        camera.fail(String::utf8(gpu_bridge_error()));
    }
}

Camera::~Camera() {
    gpu_bridge_source_close(source);
    for (auto &slot : slots) {
        // A skipped slot can still have outstanding producer work.
        if (slot.last_signal) {
            VkSemaphoreWaitInfo info{VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO};
            info.semaphoreCount = 1;
            info.pSemaphores = &slot.timeline;
            info.pValues = &slot.last_signal;
            ok(vkWaitSemaphoresKHR(device, &info, UINT64_MAX), "wait for final copy");
        }
        if (slot.timeline) vkDestroySemaphore(device, slot.timeline, nullptr);
        if (slot.image) vkDestroyImage(device, slot.image, nullptr);
        if (slot.memory) vkFreeMemory(device, slot.memory, nullptr);
    }
}
