/** Headless Fleet controller. It registers no custom element and touches no DOM on import. */

export { controlFromHeld, FleetControl, mapGamepad, mapKeyboard, neutralControls } from "./controls.ts";
export type { FleetControllerProps } from "./fleet.ts";
export { DEFAULT_STATUS, DEFAULT_VIEWER_PREFIX, FleetController } from "./fleet.ts";
export type { AgentKind, ControlInput, FleetAgent, FleetStatus } from "./schemas.ts";
export { controlRtt, FleetStatusSchema, leaseState, parseFleetStatus } from "./schemas.ts";
