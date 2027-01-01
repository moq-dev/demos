import { expect, test } from "bun:test";

test("the viewer and simulator share the exact same yard", async () => {
	const layout = (path: string) => Bun.file(new URL(path, import.meta.url)).bytes();
	expect(await layout("./yard_layout.json")).toEqual(await layout("../../sim/yard_layout.json"));
});
