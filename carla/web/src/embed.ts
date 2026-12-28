/**
 * CARLA teleoperation without its UI, for a page that draws its own controls.
 *
 * Importing this registers no element and touches no DOM.
 *
 * @module
 */

export { partition, type RemoteDriver } from "./drivers.ts";
export { applyKeys, REST } from "./input.ts";
export { Interaction } from "./interaction.ts";
export { CAMERAS, type Camera, parseCamera } from "./paths.ts";
export { type DriverEntry, type DriveState, type Gear, type TruckStatus, TruckStatusSchema } from "./schemas.ts";
export { Truck, type TruckConfig } from "./truck.ts";
