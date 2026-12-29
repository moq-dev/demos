#ifndef FLEET_BRIDGE_MODULE_H
#define FLEET_BRIDGE_MODULE_H

#include <stdint.h>
#include <vulkan/vulkan.h>
#include "gpu_bridge.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef struct FleetBridgeDevice FleetBridgeDevice;
typedef struct FleetBridgeCamera FleetBridgeCamera;
/* Exported by the patched Godot Vulkan driver. The module never submits on a
 * guessed queue or through the public main RenderingDevice. */
int fleet_bridge_submit(VkQueue queue, VkCommandBuffer command_buffer, VkSemaphore timeline, uint64_t value);

typedef struct FleetBridgeVulkanDevice {
    VkInstance instance;
    VkPhysicalDevice physical_device;
    VkDevice device;
    VkQueue graphics_queue;
    uint32_t graphics_queue_family;
    VkPhysicalDeviceProperties properties;
    VkPhysicalDeviceMemoryProperties memory_properties;
    VkBool32 timeline_semaphore_enabled;
} FleetBridgeVulkanDevice;

/* The module is enabled only after these extension entry points and features
 * were enabled during Godot's device creation. */
int fleet_bridge_validate_device(const FleetBridgeVulkanDevice *device, const char **error);
FleetBridgeDevice *fleet_bridge_device_open(const FleetBridgeVulkanDevice *device,
                                             const char *socket,
                                             uint32_t backend,
                                             uint32_t capacity_enabled,
                                             uint32_t hd,
                                             uint32_t sd,
                                             const char **error);
void fleet_bridge_device_close(FleetBridgeDevice *device);

/* Register a bridge SubViewport target. target_usage must include
 * VK_IMAGE_USAGE_TRANSFER_SRC_BIT. The module never reads pixels on the CPU. */
FleetBridgeCamera *fleet_bridge_camera_open(FleetBridgeDevice *device,
                                             const char *stream,
                                             VkImage target,
                                             VkFormat target_format,
                                             VkImageUsageFlags target_usage,
                                             VkExtent2D target_extent,
                                             uint32_t channels,
                                             const char **error);
void fleet_bridge_camera_close(FleetBridgeCamera *camera);
int fleet_bridge_camera_wanted(const FleetBridgeCamera *camera);

/* Called on Godot's rendering queue after the SubViewport has rendered. */
int fleet_bridge_camera_capture(FleetBridgeCamera *camera,
                                VkCommandBuffer command_buffer,
                                uint64_t frame,
                                uint64_t timestamp_us,
                                const char **error);
void fleet_bridge_camera_fail(FleetBridgeCamera *camera, const char *message);

#ifdef __cplusplus
}
#endif
#endif
