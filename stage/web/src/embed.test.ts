import { expect, test } from "bun:test";
import Stage, { DEFAULT_BROADCAST, StageRenderer } from "./embed.ts";

test("the embed entry point is DOM-free and exposes the viewer hooks", () => {
	expect(Stage).toBeDefined();
	expect(DEFAULT_BROADCAST).toBe("stage/bay");
	expect(StageRenderer).toBeDefined();
});
