import { expect, test } from "bun:test";

for (const file of ["yard_layout.json", "yard_aerial.json", "yard_aerial.webp"]) {
	test(`the viewer and simulator share the exact same ${file}`, async () => {
		const bytes = (path: string) => Bun.file(new URL(path, import.meta.url)).bytes();
		expect(await bytes(`./${file}`)).toEqual(await bytes(`../../sim/${file}`));
	});
}
