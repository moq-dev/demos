import { create } from "@moq/demo-ui/dom";
import { icon } from "./icons.ts";
import type { AgentKind } from "./schemas.ts";

const groups = {
	car: [
		["Gas / reverse", "W", "S"],
		["Steer", "A", "D"],
		["Brake", "Space"],
	],
	robot: [
		["Drive", "W", "S"],
		["Turn", "A", "D"],
	],
	drone: [
		["Fly", "W", "A", "S", "D"],
		["Yaw", "Q", "E"],
		["Altitude", "Shift", "Space"],
	],
};
const codes: Record<string, string[]> = {
	W: ["KeyW", "ArrowUp"],
	S: ["KeyS", "ArrowDown"],
	A: ["KeyA", "ArrowLeft"],
	D: ["KeyD", "ArrowRight"],
	Shift: ["ShiftLeft", "ShiftRight"],
};

export class Hints {
	readonly element = create("div", { className: "hints" });
	#kind?: AgentKind;
	#keys = new Map<HTMLElement, string[]>();
	update(kind: AgentKind | undefined, held?: ReadonlySet<string>) {
		if (kind !== this.#kind) {
			this.#kind = kind;
			this.#keys.clear();
			this.element.replaceChildren();
			if (!kind) return;
			this.element.append(icon("gamepad"));
			for (const [label, ...names] of groups[kind]) {
				const group = create("span");
				for (const name of names) {
					const key = create("kbd", {}, name);
					this.#keys.set(key, codes[name] ?? [name.length === 1 ? `Key${name}` : name]);
					group.append(key);
				}
				group.append(label);
				this.element.append(group);
			}
		}
		for (const [key, names] of this.#keys)
			key.classList.toggle(
				"held",
				names.some((name) => held?.has(name)),
			);
	}
}
