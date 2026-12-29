import { testEmbedContract } from "@moq-demos/ui/test-dom";

await import("@moq/demo-voice/element");

testEmbedContract({
	tag: "moq-voice",
	element: import.meta.resolve("@moq/demo-voice/element"),
	embed: import.meta.resolve("@moq/demo-voice/embed"),
	invalid: { "token-url": "https://other.example/token" },
});
