/**
 * MoQ World without its UI, for a page that draws its own controls.
 *
 * Importing this registers no element and touches no DOM.
 *
 * @module
 */

export { Controls, type ControlsProps } from "./controls.ts";
export type { Paint, Sample } from "./latency.ts";
export { World, type WorldProps } from "./world.ts";
