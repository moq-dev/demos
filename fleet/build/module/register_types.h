#pragma once

#include "modules/register_module_types.h"
#include "core/templates/rid.h"

void initialize_fleet_bridge_module(ModuleInitializationLevel p_level);
void uninitialize_fleet_bridge_module(ModuleInitializationLevel p_level);
void fleet_viewport_drawn(RID viewport, RID target);
