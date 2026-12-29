import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { Stage } from "./embed.ts";
import template from "./view.html?raw";

export function mount(root: ShadowRoot, connection: BorrowedConnection, broadcast: string | undefined): () => void {
	const content = document.createElement("template");
	content.innerHTML = template;
	root.append(content.content);
	const canvas = root.querySelector<HTMLCanvasElement>("#view");
	const status = root.querySelector<HTMLElement>("#status");
	const hud = root.querySelector<HTMLElement>("#hud");
	if (!canvas || !status || !hud) throw new Error("Stage template is incomplete");
	const stage = new Stage(connection, { broadcast, canvas });
	const resize = () =>
		stage.renderer?.resize(canvas.clientWidth || canvas.width || 1, canvas.clientHeight || canvas.height || 1);
	const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(resize);
	observer?.observe(canvas);
	const timer = window.setInterval(() => {
		status.textContent = stage.message;
		hud.textContent = `${stage.stats.stateKbps.toFixed(1)} kbps · ${stage.stats.assetMegabytes.toFixed(2)} MB assets`;
	}, 250);
	resize();
	return () => {
		window.clearInterval(timer);
		observer?.disconnect();
		stage.close();
	};
}
