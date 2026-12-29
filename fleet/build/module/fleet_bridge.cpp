#include "godot_gpu_bridge_module.h"

#include <algorithm>
#include <array>
#include <cerrno>
#include <cstring>
#include <string>
#include <utility>
#include <vector>
#include <unistd.h>

constexpr uint32_t kSlotCount = 3;
constexpr VkDeviceSize kDedicatedOffset = 0;
constexpr VkImageUsageFlags kSlotUsage = VK_IMAGE_USAGE_TRANSFER_DST_BIT |
                                           VK_IMAGE_USAGE_SAMPLED_BIT |
                                           VK_IMAGE_USAGE_STORAGE_BIT;
constexpr VkPipelineStageFlags2 kGraphicsStage = VK_PIPELINE_STAGE_2_ALL_GRAPHICS_BIT;
constexpr VkAccessFlags2 kTransferRead = VK_ACCESS_2_TRANSFER_READ_BIT;
constexpr VkAccessFlags2 kTransferWrite = VK_ACCESS_2_TRANSFER_WRITE_BIT;
constexpr VkAccessFlags2 kNone = 0;

thread_local std::string g_error;

void set_error(const char *message) { g_error = message ? message : "fleet bridge error"; }
void set_error(const std::string &message) { g_error = message; }
const char *error_ptr(const char **error) {
    if (error) *error = g_error.c_str();
    return g_error.c_str();
}

bool ok(VkResult result, const char *what, const char **error) {
    if (result == VK_SUCCESS) return true;
    set_error(std::string(what) + " failed with VkResult " + std::to_string(static_cast<int>(result)));
    error_ptr(error);
    return false;
}

struct DeviceApi {
    PFN_vkGetMemoryFdKHR get_memory_fd = nullptr;
    PFN_vkGetSemaphoreFdKHR get_semaphore_fd = nullptr;

    bool load(VkDevice device, const char **error) {
        get_memory_fd = reinterpret_cast<PFN_vkGetMemoryFdKHR>(vkGetDeviceProcAddr(device, "vkGetMemoryFdKHR"));
        get_semaphore_fd = reinterpret_cast<PFN_vkGetSemaphoreFdKHR>(vkGetDeviceProcAddr(device, "vkGetSemaphoreFdKHR"));
        if (!get_memory_fd || !get_semaphore_fd) {
            set_error("Godot Vulkan device lacks external memory, external semaphore, or synchronization2 entry points");
            error_ptr(error);
            return false;
        }
        return true;
    }
};

struct Slot {
    VkImage image = VK_NULL_HANDLE;
    VkDeviceMemory memory = VK_NULL_HANDLE;
    VkSemaphore timeline = VK_NULL_HANDLE;
    uint64_t last_signal = 0;
};

struct FleetBridgeDevice {
    FleetBridgeVulkanDevice vk{};
    DeviceApi api{};
    GpuBridge *bridge = nullptr;
};

struct FleetBridgeCamera {
    FleetBridgeDevice *owner = nullptr;
    GpuBridgeSource *source = nullptr;
    VkImage target = VK_NULL_HANDLE;
    VkFormat target_format = VK_FORMAT_UNDEFINED;
    VkExtent2D extent{};
    VkCommandPool pool = VK_NULL_HANDLE;
    std::array<Slot, kSlotCount> slots{};
};

VkImageMemoryBarrier2 barrier(VkImage image,
                              VkImageLayout old_layout,
                              VkImageLayout new_layout,
                              VkAccessFlags2 src_access,
                              VkAccessFlags2 dst_access,
                              uint32_t src_family,
                              uint32_t dst_family) {
    VkImageMemoryBarrier2 out{VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2};
    out.srcStageMask = src_access ? kGraphicsStage : VK_PIPELINE_STAGE_2_NONE;
    out.dstStageMask = dst_access ? kGraphicsStage : VK_PIPELINE_STAGE_2_NONE;
    out.srcAccessMask = src_access;
    out.dstAccessMask = dst_access;
    out.oldLayout = old_layout;
    out.newLayout = new_layout;
    out.srcQueueFamilyIndex = src_family;
    out.dstQueueFamilyIndex = dst_family;
    out.image = image;
    out.subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1};
    return out;
}

void image_barrier(VkCommandBuffer command_buffer, const VkImageMemoryBarrier2 &image) {
    VkDependencyInfo dependency{VK_STRUCTURE_TYPE_DEPENDENCY_INFO};
    dependency.imageMemoryBarrierCount = 1;
    dependency.pImageMemoryBarriers = &image;
    vkCmdPipelineBarrier2(command_buffer, &dependency);
}

uint32_t memory_type(const FleetBridgeVulkanDevice &vk, uint32_t bits, VkMemoryPropertyFlags required) {
    for (uint32_t index = 0; index < vk.memory_properties.memoryTypeCount; ++index) {
        const auto &type = vk.memory_properties.memoryTypes[index];
        if ((bits & (1u << index)) && (type.propertyFlags & required) == required) return index;
    }
    return UINT32_MAX;
}

bool create_slot(FleetBridgeCamera &camera, Slot &slot, uint32_t &type, const char **error) {
    const auto &vk = camera.owner->vk;
    VkExternalMemoryImageCreateInfo external_image{VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO};
    external_image.handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT;
    VkImageCreateInfo image_info{VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO};
    image_info.pNext = &external_image;
    image_info.imageType = VK_IMAGE_TYPE_2D;
    image_info.format = camera.target_format;
    image_info.extent = {camera.extent.width, camera.extent.height, 1};
    image_info.mipLevels = 1;
    image_info.arrayLayers = 1;
    image_info.samples = VK_SAMPLE_COUNT_1_BIT;
    image_info.tiling = VK_IMAGE_TILING_OPTIMAL;
    image_info.usage = kSlotUsage;
    image_info.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
    image_info.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    if (!ok(vkCreateImage(vk.device, &image_info, nullptr, &slot.image), "vkCreateImage", error)) return false;

    VkMemoryRequirements requirements{};
    vkGetImageMemoryRequirements(vk.device, slot.image, &requirements);
    type = memory_type(vk, requirements.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    if (type == UINT32_MAX) {
        set_error("no device-local memory type can back the exportable slot");
        error_ptr(error);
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
    if (!ok(vkAllocateMemory(vk.device, &allocation, nullptr, &slot.memory), "vkAllocateMemory", error)) return false;
    if (!ok(vkBindImageMemory(vk.device, slot.image, slot.memory, kDedicatedOffset), "vkBindImageMemory", error)) return false;

    VkExportSemaphoreCreateInfo export_semaphore{VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO};
    export_semaphore.handleTypes = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT;
    VkSemaphoreTypeCreateInfo timeline_type{VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO};
    timeline_type.semaphoreType = VK_SEMAPHORE_TYPE_TIMELINE;
    timeline_type.initialValue = 0;
    timeline_type.pNext = &export_semaphore;
    VkSemaphoreCreateInfo semaphore{VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO};
    semaphore.pNext = &timeline_type;
    if (!ok(vkCreateSemaphore(vk.device, &semaphore, nullptr, &slot.timeline), "vkCreateSemaphore", error)) return false;
    return true;
}

void destroy_slot(const FleetBridgeVulkanDevice &vk, Slot &slot) {
    if (slot.timeline) vkDestroySemaphore(vk.device, slot.timeline, nullptr);
    if (slot.memory) vkFreeMemory(vk.device, slot.memory, nullptr);
    if (slot.image) vkDestroyImage(vk.device, slot.image, nullptr);
    slot = {};
}

bool export_slot(FleetBridgeDevice &device, const Slot &slot, GpuBridgeSlotImport &import, const char **error) {
    VkMemoryGetFdInfoKHR memory_fd{VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR};
    memory_fd.memory = slot.memory;
    memory_fd.handleType = VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT;
    if (!ok(device.api.get_memory_fd(device.vk.device, &memory_fd, &import.memory_fd), "vkGetMemoryFdKHR", error)) return false;
    VkSemaphoreGetFdInfoKHR semaphore_fd{VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR};
    semaphore_fd.semaphore = slot.timeline;
    semaphore_fd.handleType = VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT;
    if (!ok(device.api.get_semaphore_fd(device.vk.device, &semaphore_fd, &import.timeline_fd), "vkGetSemaphoreFdKHR", error)) {
        close(import.memory_fd);
        import.memory_fd = -1;
        return false;
    }
    VkMemoryRequirements requirements{};
    vkGetImageMemoryRequirements(device.vk.device, slot.image, &requirements);
    import.allocation_size = requirements.size;
    return true;
}


bool has_device_extension(VkPhysicalDevice physical_device, const char *wanted) {
    uint32_t count = 0;
    if (vkEnumerateDeviceExtensionProperties(physical_device, nullptr, &count, nullptr) != VK_SUCCESS) return false;
    std::vector<VkExtensionProperties> extensions(count);
    if (vkEnumerateDeviceExtensionProperties(physical_device, nullptr, &count, extensions.data()) != VK_SUCCESS) return false;
    return std::any_of(extensions.begin(), extensions.end(), [wanted](const VkExtensionProperties &extension) {
        return std::strcmp(extension.extensionName, wanted) == 0;
    });
}

extern "C" int fleet_bridge_validate_device(const FleetBridgeVulkanDevice *device, const char **error) {
    if (!device || !device->device || !device->physical_device) {
        set_error("Godot did not provide a Vulkan device and physical device");
        error_ptr(error);
        return 0;
    }
    for (const char *extension : {VK_KHR_EXTERNAL_MEMORY_FD_EXTENSION_NAME,
                                 VK_KHR_EXTERNAL_SEMAPHORE_FD_EXTENSION_NAME,
                                 VK_KHR_TIMELINE_SEMAPHORE_EXTENSION_NAME}) {
        if (!has_device_extension(device->physical_device, extension)) {
            set_error(std::string("Godot Vulkan device lacks required extension ") + extension);
            error_ptr(error);
            return 0;
        }
    }
    VkPhysicalDeviceTimelineSemaphoreFeatures timeline{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES};
    VkPhysicalDeviceFeatures2 features{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2};
    features.pNext = &timeline;
    vkGetPhysicalDeviceFeatures2(device->physical_device, &features);
    if (!timeline.timelineSemaphore || !device->timeline_semaphore_enabled) {
        set_error("Godot Vulkan device did not enable timelineSemaphore");
        error_ptr(error);
        return 0;
    }
    DeviceApi api;
    return api.load(device->device, error) ? 1 : 0;
}

extern "C" FleetBridgeDevice *fleet_bridge_device_open(const FleetBridgeVulkanDevice *device,
                                                         const char *socket,
                                                         uint32_t backend,
                                                         uint32_t capacity_enabled,
                                                         uint32_t hd,
                                                         uint32_t sd,
                                                         const char **error) {
    if (!device || !socket || !fleet_bridge_validate_device(device, error)) return nullptr;
    auto *out = new FleetBridgeDevice;
    out->vk = *device;
    if (out->vk.memory_properties.memoryTypeCount == 0) {
        vkGetPhysicalDeviceMemoryProperties(out->vk.physical_device, &out->vk.memory_properties);
    }
    if (!out->api.load(device->device, error)) { delete out; return nullptr; }
    GpuBridgeConfig config = GPU_BRIDGE_CONFIG_INIT;
    config.backend = backend;
    config.socket = socket;
    /* Fleet defaults to measured admission. A caller can pass 1 with explicit
     * budgets, while 0 still means probe for this module. */
    config.capacity_enabled = (capacity_enabled == 0 && hd == 0 && sd == 0)
                                  ? GPU_BRIDGE_CAPACITY_PROBE
                                  : capacity_enabled;
    config.hd = hd;
    config.sd = sd;
    out->bridge = gpu_bridge_open(GPU_BRIDGE_ABI_VERSION, &config);
    if (!out->bridge) {
        set_error(gpu_bridge_error());
        error_ptr(error);
        delete out;
        return nullptr;
    }
    return out;
}

extern "C" void fleet_bridge_device_close(FleetBridgeDevice *device) {
    if (!device) return;
    if (device->bridge) gpu_bridge_close(device->bridge);
    delete device;
}

extern "C" FleetBridgeCamera *fleet_bridge_camera_open(FleetBridgeDevice *device,
                                                         const char *stream,
                                                         VkImage target,
                                                         VkFormat target_format,
                                                         VkImageUsageFlags target_usage,
                                                         VkExtent2D target_extent,
                                                         uint32_t channels,
                                                         const char **error) {
    if (!device || !stream || !target || target_extent.width == 0 || target_extent.height == 0) {
        set_error("camera registration requires a device, stream, target, and non-zero extent");
        error_ptr(error);
        return nullptr;
    }
    if ((target_usage & VK_IMAGE_USAGE_TRANSFER_SRC_BIT) == 0) {
        set_error("SubViewport target lacks VK_IMAGE_USAGE_TRANSFER_SRC_BIT; refusing a CPU or guessed-handle fallback");
        error_ptr(error);
        return nullptr;
    }
    if (target_format != VK_FORMAT_R8G8B8A8_UNORM && target_format != VK_FORMAT_B8G8R8A8_UNORM) {
        set_error("SubViewport target must be RGBA8_UNORM or BGRA8_UNORM");
        error_ptr(error);
        return nullptr;
    }
    auto *camera = new FleetBridgeCamera;
    camera->owner = device;
    camera->target = target;
    camera->target_format = target_format;
    camera->extent = target_extent;
    VkCommandPoolCreateInfo pool{VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO};
    pool.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    pool.queueFamilyIndex = device->vk.graphics_queue_family;
    if (!ok(vkCreateCommandPool(device->vk.device, &pool, nullptr, &camera->pool), "vkCreateCommandPool", error)) { delete camera; return nullptr; }
    std::array<GpuBridgeSlotImport, kSlotCount> imports{};
    for (auto &import : imports) { import.memory_fd = -1; import.timeline_fd = -1; }
    for (size_t i = 0; i < camera->slots.size(); ++i) {
        uint32_t type = 0;
        if (!create_slot(*camera, camera->slots[i], type, error) ||
            !export_slot(*device, camera->slots[i], imports[i], error)) {
            for (auto &entry : imports) { if (entry.memory_fd >= 0) close(entry.memory_fd); if (entry.timeline_fd >= 0) close(entry.timeline_fd); }
            for (auto &slot : camera->slots) destroy_slot(device->vk, slot);
            vkDestroyCommandPool(device->vk.device, camera->pool, nullptr);
            delete camera;
            return nullptr;
        }
        imports[i].memory_type = type;
    }
    GpuBridgeSourceConfig config = GPU_BRIDGE_SOURCE_CONFIG_INIT;
    config.channels = channels;
    config.stream = stream;
    VkPhysicalDeviceIDProperties ids{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES};
    VkPhysicalDeviceProperties2 properties{VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2};
    properties.pNext = &ids;
    vkGetPhysicalDeviceProperties2(device->vk.physical_device, &properties);
    std::copy(std::begin(ids.deviceUUID), std::end(ids.deviceUUID), std::begin(config.device_uuid));
    std::copy(std::begin(ids.driverUUID), std::end(ids.driverUUID), std::begin(config.driver_uuid));
    config.width = target_extent.width;
    config.height = target_extent.height;
    camera->source = gpu_bridge_source_open(device->bridge, &config, imports.data(), kSlotCount);
    if (!camera->source) {
        set_error(gpu_bridge_error());
        error_ptr(error);
        for (auto &slot : camera->slots) destroy_slot(device->vk, slot);
        vkDestroyCommandPool(device->vk.device, camera->pool, nullptr);
        delete camera;
        return nullptr;
    }
    return camera;
}

extern "C" void fleet_bridge_camera_close(FleetBridgeCamera *camera) {
    if (!camera) return;
    gpu_bridge_source_close(camera->source);
    vkDeviceWaitIdle(camera->owner->vk.device);
    for (auto &slot : camera->slots) destroy_slot(camera->owner->vk, slot);
    vkDestroyCommandPool(camera->owner->vk.device, camera->pool, nullptr);
    delete camera;
}

extern "C" int fleet_bridge_camera_wanted(const FleetBridgeCamera *camera) {
    if (!camera || !camera->source) return 0;
    return gpu_bridge_source_wanted(camera->source);
}

extern "C" int fleet_bridge_camera_capture(FleetBridgeCamera *camera,
                                             VkCommandBuffer command_buffer,
                                             uint64_t frame,
                                             uint64_t timestamp_us,
                                             const char **error) {
    if (!camera || !camera->source || !command_buffer) {
        set_error("capture requires a live camera and command buffer");
        error_ptr(error);
        return -1;
    }
    if (!fleet_bridge_camera_wanted(camera)) return 0;
    GpuBridgeLease lease{};
    const int acquired = gpu_bridge_source_acquire(camera->source, &lease);
    if (acquired <= 0) {
        if (acquired < 0) { set_error(gpu_bridge_error()); error_ptr(error); }
        return acquired;
    }
    if (lease.slot >= camera->slots.size()) {
        set_error("bridge returned an invalid slot index");
        error_ptr(error);
        gpu_bridge_source_fail(camera->source, g_error.c_str());
        return -1;
    }
    Slot &slot = camera->slots[lease.slot];
    if (lease.previous != GPU_BRIDGE_SLOT_FRESH) {
        image_barrier(command_buffer, barrier(slot.image, VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_GENERAL,
                                              kNone, kTransferWrite, VK_QUEUE_FAMILY_EXTERNAL,
                                              camera->owner->vk.graphics_queue_family));
    }
    image_barrier(command_buffer, barrier(camera->target, VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
                                          VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                                          VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT, kTransferRead,
                                          VK_QUEUE_FAMILY_IGNORED, VK_QUEUE_FAMILY_IGNORED));
    VkImageCopy copy{};
    copy.srcSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.dstSubresource = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1};
    copy.extent = {camera->extent.width, camera->extent.height, 1};
    vkCmdCopyImage(command_buffer, camera->target, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                   slot.image, VK_IMAGE_LAYOUT_GENERAL, 1, &copy);
    image_barrier(command_buffer, barrier(camera->target, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                                          VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
                                          kTransferRead, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT,
                                          VK_QUEUE_FAMILY_IGNORED, VK_QUEUE_FAMILY_IGNORED));
    image_barrier(command_buffer, barrier(slot.image, VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_GENERAL,
                                          kTransferWrite, kNone, camera->owner->vk.graphics_queue_family,
                                          VK_QUEUE_FAMILY_EXTERNAL));
    if (fleet_bridge_submit(camera->owner->vk.graphics_queue, command_buffer, slot.timeline, lease.ready) != 0) {
        set_error("patched Godot fleet_bridge_submit rejected the graphics submission");
        error_ptr(error);
        /* No command was accepted, so the linear lease can be returned. */
        if (gpu_bridge_source_cancel(camera->source, &lease) != 0) {
            set_error(gpu_bridge_error());
        }
        return -1;
    }
    if (gpu_bridge_source_submit(camera->source, &lease, frame, timestamp_us) != 0) {
        set_error(gpu_bridge_error());
        error_ptr(error);
        /* The queue submission already happened. A failed bridge handoff is
         * terminal and the source must not be reused or silently leak a lease. */
        gpu_bridge_source_fail(camera->source, g_error.c_str());
        return -1;
    }
    slot.last_signal = lease.ready;
    return 0;
}

extern "C" void fleet_bridge_camera_fail(FleetBridgeCamera *camera, const char *message) {
    if (camera && camera->source) gpu_bridge_source_fail(camera->source, message ? message : "Godot capture failed");
}
