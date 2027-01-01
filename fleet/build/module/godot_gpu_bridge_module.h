#pragma once

#include "drivers/vulkan/rendering_device_driver_vulkan.h"
#include "include/gpu_bridge.h"

#include <array>

uint64_t fleet_monotonic_time_us();

// The render thread owns each camera until its one pending callback
// completes, including when the command buffer is abandoned.
struct Camera {
    struct Slot {
        VkImage image = VK_NULL_HANDLE;
        VkDeviceMemory memory = VK_NULL_HANDLE;
        VkSemaphore timeline = VK_NULL_HANDLE;
        uint64_t last_signal = 0;
    };
    std::array<Slot, 3> slots{};
    VkDevice device = VK_NULL_HANDLE;
    VkPhysicalDevice physical = VK_NULL_HANDLE;
    uint32_t family = 0;
    GpuBridgeSource *source = nullptr;
    String stream;
    VkImage image = VK_NULL_HANDLE;
    VkExtent2D extent{};
    VkFormat format = VK_FORMAT_UNDEFINED;
    GpuBridgeLease lease{};
    uint64_t frame = 0;
    uint64_t capture_us = 0;
    bool failed = false;

    bool open(GpuBridge *bridge, const String &stream, RID texture);
    void draw(RID texture);
    void fail(String reason);
    static void record(RDD *driver, RDD::CommandBufferID id, void *userdata);
    static void submitted(void *userdata, bool success);
    ~Camera();
};
