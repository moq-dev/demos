import { testEmbedContract } from "../../shared/test/test-dom.ts";

await import("@moq/demo-voice/element");

testEmbedContract({
	tag: "moq-voice",
	element: import.meta.resolve("@moq/demo-voice/element"),
	embed: import.meta.resolve("@moq/demo-voice/embed"),
	backgroundAudio: true,
	invalid: { "token-url": "https://other.example/token" },
});
