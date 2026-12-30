import { mock } from "bun:test";
import { testEmbedContract } from "../../../shared/test/test-dom.ts";

// happy-dom has no GPU, without which the player reads nothing.
Object.assign(HTMLCanvasElement.prototype, {
	getContext: () => ({ getExtension: () => ({ loseContext: () => {} }) }),
});
mock.module("./renderer.ts", () => ({
	SHADING: ["RGB"],
	Renderer: class {
		draw() {}
		close() {}
	},
}));
await import("@moq/demo-pointcloud/element");

testEmbedContract({
	tag: "moq-pointcloud",
	element: import.meta.resolve("@moq/demo-pointcloud/element"),
	embed: import.meta.resolve("@moq/demo-pointcloud/embed"),
	invalid: { broadcast: "/bad" },
});
