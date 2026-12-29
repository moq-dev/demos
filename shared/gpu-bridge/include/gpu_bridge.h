#ifndef GPU_BRIDGE_H
#define GPU_BRIDGE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Linux. Strings are NUL-terminated UTF-8, borrowed for the call. Serialize
 * operations on a source. Close every source before closing its bridge. Close
 * once, with no concurrent users. NULL closes are harmless. On failure, opens
 * return NULL and integer functions return -1. */
#define GPU_BRIDGE_ABI_VERSION 2u
typedef struct GpuBridge GpuBridge;
typedef struct GpuBridgeSource GpuBridgeSource;

/* AUTO chooses the build default (NVENC if compiled, otherwise Vulkan).
 * An unavailable backend fails at open. There is no runtime fallback. */
#define GPU_BRIDGE_BACKEND_AUTO 0u
#define GPU_BRIDGE_BACKEND_NVENC 1u
#define GPU_BRIDGE_BACKEND_VULKAN 2u
#define GPU_BRIDGE_CAPACITY_UNLIMITED 0u
#define GPU_BRIDGE_CAPACITY_EXPLICIT 1u
#define GPU_BRIDGE_CAPACITY_PROBE 2u

typedef struct GpuBridgeConfig {
	uint32_t struct_size;
	uint32_t backend;
	const char *socket;
	/* 0 requires both counts zero and means unlimited. 1 enables Status
	 * events and exact concurrent encoder limits, including zero. 2 also
	 * enables Status, and opens real hardware sessions at the first source
	 * registration to learn how many of these counts fit at once. They must not
	 * both be zero. Keep them low on a GPU that others use. */
	uint32_t capacity_mode;
	uint32_t hd;
	uint32_t sd;
} GpuBridgeConfig;

#define GPU_BRIDGE_CONFIG_INIT { sizeof(GpuBridgeConfig), GPU_BRIDGE_BACKEND_AUTO, NULL, 0, 0, 0 }

GpuBridge *gpu_bridge_open(uint32_t abi_version, const GpuBridgeConfig *config);
void gpu_bridge_close(GpuBridge *bridge);

#define GPU_BRIDGE_RGBA 0u
#define GPU_BRIDGE_BGRA 1u

typedef struct GpuBridgeSourceConfig {
	uint32_t struct_size;
	uint32_t channels;
	const char *stream;
	/* Nonzero VkPhysicalDeviceIDProperties UUIDs, shared across the stream. */
	uint8_t device_uuid[16];
	uint8_t driver_uuid[16];
	/* Both nonzero and even. */
	uint32_t width;
	uint32_t height;
} GpuBridgeSourceConfig;

#define GPU_BRIDGE_SOURCE_CONFIG_INIT { sizeof(GpuBridgeSourceConfig), GPU_BRIDGE_RGBA, NULL, {0}, {0}, 0, 0 }

/* Each slot exports one exclusive, optimally tiled 2D RGBA8/BGRA8 UNORM
 * image, one mip, layer and sample, no create flags, with usage TRANSFER_DST
 * | SAMPLED | STORAGE. Bind at offset 0 to a dedicated allocation. Export
 * that memory and a timeline semaphore starting at 0 as Vulkan opaque FDs. */
typedef struct GpuBridgeSlotImport {
	int memory_fd;
	int timeline_fd;
	uint64_t allocation_size;
	uint32_t memory_type;
} GpuBridgeSlotImport;

/* Supply a writable array of slot_count > 0 entries with distinct owned FDs.
 * Every call takes all descriptors, even on failure, and writes -1 to every
 * FD field. Registration succeeds only if every slot imports. The producer
 * keeps all Vulkan objects alive through source close and its own final GPU
 * work. Slot indices follow array order. */
GpuBridgeSource *gpu_bridge_source_open(GpuBridge *bridge, const GpuBridgeSourceConfig *config,
                                        GpuBridgeSlotImport *slots, uint32_t slot_count);

/* 1 when wanted, 0 when idle, -1 on error (including NULL or failed). */
int gpu_bridge_source_wanted(const GpuBridgeSource *source);

#define GPU_BRIDGE_SLOT_FRESH 0u
#define GPU_BRIDGE_SLOT_ENCODED 1u
#define GPU_BRIDGE_SLOT_SKIPPED 2u

typedef struct GpuBridgeLease {
	uint64_t token;
	uint32_t slot;
	uint32_t previous;
	uint64_t wait;
	uint64_t ready;
} GpuBridgeLease;

/* 1 writes a lease, 0 means busy (drop the picture), -1 means error.
 * Use a separate output for each outstanding lease. Return it unchanged to
 * the same source exactly once. Successful submit/cancel clears its token. */
int gpu_bridge_source_acquire(GpuBridgeSource *source, GpuBridgeLease *lease);

/* Before submit, queue on one queue, covering the whole color subresource:
 * unless FRESH, wait for 'wait' (encoder completion for ENCODED, producer
 * ready for SKIPPED), acquire from VK_QUEUE_FAMILY_EXTERNAL GENERAL->GENERAL,
 * then write. For every frame transition to GENERAL, release to EXTERNAL
 * GENERAL->GENERAL and signal 'ready'. Leave image and timeline alone until
 * the next acquire. Cancel only if no work was queued. On partial submission
 * or a failed handoff, fail the source and close it. Success returns 0. */
int gpu_bridge_source_submit(GpuBridgeSource *source, GpuBridgeLease *lease, uint64_t frame, uint64_t timestamp_us);
int gpu_bridge_source_cancel(GpuBridgeSource *source, GpuBridgeLease *lease);

/* Report a terminal producer failure to the worker. Returns 0 on success.
 * Only close may follow. Close waits for encoder reads, diagnoses outstanding
 * leases, and frees the handle. Wait for producer copies before destruction. */
int gpu_bridge_source_fail(GpuBridgeSource *source, const char *message);
void gpu_bridge_source_close(GpuBridgeSource *source);

/* Thread-local, empty after success, valid until the next non-error call. */
const char *gpu_bridge_error(void);

#ifdef __cplusplus
}
#endif
#endif
