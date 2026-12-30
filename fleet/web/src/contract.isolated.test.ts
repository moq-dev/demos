import { testEmbedContract } from "../../../shared/test/test-dom.ts";

await import("@moq/demo-fleet/element");

testEmbedContract({
	tag: "moq-fleet",
	element: import.meta.resolve("@moq/demo-fleet/element"),
	embed: import.meta.resolve("@moq/demo-fleet/embed"),
	invalid: { status: "/bad", "viewer-prefix": "/bad" },
});
