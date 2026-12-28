import { Effect } from "@moq/signals";
import * as DOM from "@moq-demos/ui/dom";
import type MoqBoy from "../element.ts";
import { grid } from "./components/grid.ts";
import { tuner } from "./components/tuner.ts";

/** Render the UI for `boy` into `root`, returning the function that removes it. */
export function mount(boy: MoqBoy, root: ShadowRoot, compact: boolean): () => void {
	const effect = new Effect();
	const stage = grid(effect, boy, compact);
	DOM.render(effect, root, stage);
	if (compact) DOM.render(effect, stage, tuner(effect, boy));
	return () => effect.close();
}
