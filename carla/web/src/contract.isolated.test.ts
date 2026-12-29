import { mock } from "bun:test";
import { testEmbedContract } from "@moq-demos/ui/test-dom";

// Vite's `import.meta.glob` finds the baked maps, which these tests do not draw.
mock.module("./maps/index.ts", () => ({ preloadAerials: () => {}, loadRoadMap: async () => undefined }));
await import("@moq/demo-carla/element");

testEmbedContract({
	tag: "moq-carla",
	element: import.meta.resolve("@moq/demo-carla/element"),
	embed: import.meta.resolve("@moq/demo-carla/embed"),
});
