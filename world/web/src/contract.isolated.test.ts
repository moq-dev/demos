import { testEmbedContract } from "../../../shared/test/test-dom.ts";

await import("@moq/demo-world/element");

testEmbedContract({
	tag: "moq-world",
	element: import.meta.resolve("@moq/demo-world/element"),
	embed: import.meta.resolve("@moq/demo-world/embed"),
	invalid: { broadcast: "/bad", "viewer-prefix": "/bad" },
});
