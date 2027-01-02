import { afterAll, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Duration, timeoutSignal } from "@moq/clock";
import * as Moq from "@moq/net";
import type { EmbedProps } from "../ui/src/embed.ts";
import { type EmbedContract, embedChecks } from "./test-dom.ts";

const { EMBED_ATTRIBUTES, EmbedElement } = await import("../ui/src/embed.ts");

const [registers, headless, own, lent, theme] = Object.values(embedChecks);
const dir = mkdtempSync(join(tmpdir(), "embed-contract-"));
afterAll(() => rmSync(dir, { recursive: true }));

function entry(name: string, source: string): string {
	const file = join(dir, `${name}.ts`);
	writeFileSync(file, source);
	return pathToFileURL(file).href;
}

let tags = 0;

/** A demo that follows the contract, except for `broken`. */
function demo(broken: Partial<EmbedProps> = {}): EmbedContract {
	const tag = `x-contract-${++tags}`;
	class Demo extends EmbedElement {
		static observedAttributes = EMBED_ATTRIBUTES;
		constructor() {
			super({ name: "Demo", css: "", connect: (enabled) => new Moq.Connection({ enabled }), play, ...broken });
		}
	}
	customElements.define(tag, Demo);
	const element = entry(tag, `export default customElements.get(${JSON.stringify(tag)});`);
	return { tag, element, embed: entry(`${tag}-embed`, "export const x = 1;") };
}

const play: EmbedProps["play"] = ({ root, connection }) => {
	root.append(document.createElement("div"));
	const announced = connection.announced();
	const input = new AbortController();
	window.addEventListener("keydown", () => {}, { signal: input.signal });
	let frame = 0;
	const tick = () => {
		frame = requestAnimationFrame(tick);
	};
	tick();
	return () => {
		cancelAnimationFrame(frame);
		input.abort();
		announced.close();
	};
};

test("a demo that keeps the contract passes every check", async () => {
	const contract = demo();
	for (const check of Object.values(embedChecks)) await check(contract);
});

test("an element that is unregistered or off the shared base is refused", async () => {
	const contract = demo();
	await expect(registers({ ...contract, tag: "x-other" })).rejects.toThrow();
	customElements.define("x-bare", class extends HTMLElement {});
	const element = entry("bare", `export default customElements.get("x-bare");`);
	await expect(registers({ ...contract, tag: "x-bare", element })).rejects.toThrow();
});

test("an embed entry that needs a DOM or registers an element is refused", async () => {
	const contract = demo();
	const touches = entry("touches", `export const title = document.title;`);
	await expect(headless({ ...contract, embed: touches })).rejects.toThrow("needs a DOM");
	const defines = entry("defines", `customElements.define("x-y", class {}); export const x = 1;`);
	await expect(headless({ ...contract, embed: defines })).rejects.toThrow();
});

test("a compact-only demo keeps its visibility gate through a full layout request", async () => {
	const contract = demo({ layout: "compact-only" });
	await expect(own(contract)).rejects.toThrow();
	await own({ ...contract, compactOnly: true });
	await lent({ ...contract, compactOnly: true });
});

test("full-layout backgroundAudio must match the declared contract", async () => {
	const background = demo({ backgroundAudio: true });
	await expect(own(background)).rejects.toThrow();
	await own({ ...background, backgroundAudio: true });
	await lent({ ...background, backgroundAudio: true });

	const parked = demo();
	await expect(own({ ...parked, backgroundAudio: true })).rejects.toThrow();

	const compact = demo({ layout: "compact-only", backgroundAudio: true });
	await own({ ...compact, compactOnly: true });
	await lent({ ...compact, compactOnly: true });
});

test("a page landmark in either layout is refused", async () => {
	for (const compact of [true, false]) {
		const contract = demo({
			play: (stage) => {
				if (stage.compact === compact) stage.root.append(document.createElement("main"));
				return play(stage);
			},
		});
		await expect(own(contract)).rejects.toThrow();
	}
});

const leaks: Record<string, EmbedProps["play"]> = {
	"a clock timer": (stage) => {
		timeoutSignal(Duration.secs(30));
		return play(stage);
	},
	"a resize observer": (stage) => {
		new ResizeObserver(() => {}).observe(stage.root.host);
		return play(stage);
	},
	"an intersection observer": (stage) => {
		new IntersectionObserver(() => {}).observe(stage.root.host);
		return play(stage);
	},
	"a window key listener": (stage) => {
		window.addEventListener("keydown", () => {});
		return play(stage);
	},
	"a host element listener": (stage) => {
		stage.root.host.addEventListener("pointerdown", () => {});
		return play(stage);
	},
	"an animation loop": (stage) => {
		const tick = () => requestAnimationFrame(tick);
		tick();
		return play(stage);
	},
	"rendered content": (stage) => {
		stage.root.host.append(document.createElement("div"));
		return play(stage);
	},
};
for (const [name, broken] of Object.entries(leaks)) {
	test(`an idle demo still holding ${name} is refused`, async () => {
		await expect(own(demo({ play: broken }))).rejects.toThrow();
		await expect(lent(demo({ play: broken }))).rejects.toThrow();
	});
}

test("an idle demo still reading or publishing on the lent origin is refused", async () => {
	for (const hold of [
		(origin: Moq.Origin.Table) => origin.announced(),
		(origin: Moq.Origin.Table) => origin.follow(Moq.Path.from("demo")),
		(origin: Moq.Origin.Table) => origin.route(Moq.Path.from("viewer/demo"), { hidden: true }),
	]) {
		const contract = demo({
			play: (stage) => {
				const origin = stage.connection.origin.peek();
				if (origin) hold(origin);
				return play(stage);
			},
		});
		await expect(lent(contract)).rejects.toThrow();
	}
});

test("a demo whose own connection ignores the element is refused", async () => {
	const contract = demo({ connect: () => new Moq.Connection({ enabled: true }) });
	await expect(own(contract)).rejects.toThrow();
	await expect(lent(contract)).rejects.toThrow();
});

test("a demo that reaches past its borrowed view to the lent connection is refused", async () => {
	for (const touch of [
		(connection: Moq.Connection) => connection.close(),
		(connection: Moq.Connection) => connection.enabled.set(false),
		(connection: Moq.Connection) => connection.url.set(undefined),
		(connection: Moq.Connection) => Object.assign(connection, { close: () => {} }),
	]) {
		const contract = demo({
			play: (stage) => {
				touch((stage.root.host as InstanceType<typeof EmbedElement>).connection);
				return play(stage);
			},
		});
		await expect(lent(contract)).rejects.toThrow();
	}
});

test("a demo that overrides the theme or shadows a host token is refused", async () => {
	await expect(theme(demo({ css: ":host { --_accent: #ff0000; }" }))).rejects.toThrow();
	await expect(theme(demo({ css: ":host { --_font-mono: serif; }" }))).rejects.toThrow();
	const late = demo({
		play: (stage) => {
			const style = document.createElement("style");
			style.textContent = ":host { --color-line: red; }";
			stage.root.append(style);
			return play(stage);
		},
	});
	await expect(theme(late)).rejects.toThrow();
});
