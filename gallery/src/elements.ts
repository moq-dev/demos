import type { Page } from "./demos.ts";

/** Register a custom element. Each is its own chunk, so a page loads only what it shows. */
export const elements = {
	"moq-boy": () => import("@moq/demo-boy/element"),
	"moq-fleet": () => import("@moq/demo-fleet/element"),
	"moq-stage": () => import("@moq/demo-stage/element"),
	"moq-watch-support": () => import("@moq/watch/support/element"),
} satisfies Record<Page["tag"] | "moq-watch-support", () => Promise<unknown>>;
