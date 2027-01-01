import { expect, test } from "bun:test";
import { redirect } from "./route";

test("legacy links require an explicit project and broadcast", () => {
	for (const path of ["/", "/?name=bbb.hang", "/?project=demo", "/?name=x&project=", "/try/0123456789.hang"]) {
		expect(redirect(new URL(path, "https://moq.pub"))).toBeUndefined();
	}
});

test("explicit legacy links preserve credentials and relay selection", () => {
	expect(redirect(new URL("https://moq.watch/?project=demo&name=bbb.hang&jwt=token&source=camera"))).toBe(
		"/demo/bbb.hang?jwt=token&source=camera",
	);
});

test("legacy redirects require valid segments and ignore extra name slashes", () => {
	for (const query of [
		"project=..&name=x",
		"project=a%2Fb&name=x",
		"project=a&name=///",
		"project=a&name=x/%2e%2e/y",
	]) {
		expect(redirect(new URL(`https://moq.watch/?${query}`))).toBeUndefined();
	}
	expect(redirect(new URL("https://moq.watch/?project=a&name=/x//y/"))).toBe("/a/x/y");
});
