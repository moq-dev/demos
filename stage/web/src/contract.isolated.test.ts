import { testEmbedContract } from "@moq-demos/ui/test-dom";

await import("@moq/demo-stage/element");

testEmbedContract({
	tag: "moq-stage",
	element: import.meta.resolve("@moq/demo-stage/element"),
	embed: import.meta.resolve("@moq/demo-stage/embed"),
	invalid: { broadcast: "/bad" },
});
