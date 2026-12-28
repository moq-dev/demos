#ifndef FLEET_BRIDGE_H
#define FLEET_BRIDGE_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* The adapter refuses to claim zero-copy until Godot exposes these handles. */
#define FLEET_BRIDGE_ABI_VERSION 1u
uint32_t fleet_bridge_abi_version(void);
/* Returns -1 and reports the blocker through fleet_bridge_error(). */
int fleet_bridge_godot_vulkan_available(void);
const char *fleet_bridge_error(void);
#ifdef __cplusplus
}
#endif
#endif
