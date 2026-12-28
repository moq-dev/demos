/**
 * MoQ Boy without its UI, for a page that draws its own controls.
 *
 * Importing this registers no element and touches no DOM.
 *
 * @module
 */

export { type Dimensions, Game, type GameConfig, KEY_MAP } from "./game.ts";
export { Gamepads, type PadLike } from "./gamepad.ts";
export { players } from "./players.ts";
export { type GameStatus, GameStatusSchema } from "./schemas.ts";
