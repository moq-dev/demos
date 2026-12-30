import { testEmbedContract } from "@moq-demos/ui/test-dom";

await import("@moq/demo-fleet/element");

testEmbedContract({
	tag: "moq-fleet",
	element: import.meta.resolve("@moq/demo-fleet/element"),
	embed: import.meta.resolve("@moq/demo-fleet/embed"),
	invalid: { status: "/bad", "viewer-prefix": "/bad" },
});
