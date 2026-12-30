import { testEmbedContract } from "@moq-demos/ui/test-dom";

await import("@moq/demo-world/element");

testEmbedContract({
	tag: "moq-world",
	element: import.meta.resolve("@moq/demo-world/element"),
	embed: import.meta.resolve("@moq/demo-world/embed"),
	invalid: { broadcast: "/bad", "viewer-prefix": "/bad" },
});
