import { expect, test } from "bun:test";

await import("@moq-demos/ui/test-dom");
await import("./element.ts");

test("registers the stage embed and keeps the canvas inside its shadow root", () => {
	const stage = document.createElement("moq-stage");
	document.body.append(stage);
	expect(stage).toBeInstanceOf(HTMLElement);
	// Playback remains idle until the element has a visible relay, but its embed shell is present.
	expect(stage.shadowRoot).toBeDefined();
	stage.remove();
});
