import { testEmbedContract } from "../../../shared/test/test-dom.ts";

await import("@moq/demo-boy/element");

testEmbedContract({
	tag: "moq-boy",
	element: import.meta.resolve("@moq/demo-boy/element"),
	embed: import.meta.resolve("@moq/demo-boy/embed"),
	invalid: { prefix: "/bad", "prefix-game": "/bad", "prefix-viewer": "/bad" },
});
