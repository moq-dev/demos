import * as Moq from "@moq/net";
import type { Stage as Embed } from "@moq-demos/ui/embed";
import type { CameraController } from "./camera.ts";
import { Stage } from "./embed.ts";
import template from "./view.html?raw";

export function mount({ root, connection }: Embed, broadcast: Moq.Signals.Getter<Moq.Path.Valid>) {
	const content = document.createElement("template");
	content.innerHTML = template;
	root.append(content.content);
	const canvas = root.querySelector("canvas");
	const toolbar = root.querySelector<HTMLElement>(".toolbar");
	const select = root.querySelector("select");
	const free = root.querySelector("button");
	const status = root.querySelector('[role="status"]');
	const rate = root.querySelector("#rate");
	const video = root.querySelector("#video");
	const assets = root.querySelector("#assets");
	if (!canvas || !toolbar || !select || !free || !status || !rate || !video || !assets)
		throw new Error("Incomplete Stage template");
	const stage = new Stage(connection, { broadcast: broadcast.peek(), canvas });
	const effects = new Moq.Signals.Effect();
	effects.watch(broadcast, (path) => stage.broadcast.set(path));
	const observer = new ResizeObserver(() => stage.renderer?.resize(canvas.clientWidth, canvas.clientHeight));
	observer.observe(canvas);
	let current: CameraController | undefined;
	function option(value: string, label: string) {
		const o = document.createElement("option");
		o.value = value;
		o.textContent = label;
		return o;
	}
	const refresh = () => {
		const camera = stage.camera;
		toolbar.hidden = !camera;
		if (camera && camera !== current) {
			const { cameraPolicy, cameras } = camera.manifest;
			select.replaceChildren(option("", "Follow director"), ...cameras.map((c) => option(c.id, c.label || c.id)));
			free.disabled = !cameraPolicy.allowFreeCam;
			free.textContent = free.disabled ? "View locked" : "Free cam";
			free.title = free.disabled ? "Free camera locked by producer" : "Drag to orbit, right drag to pan, WASD to fly";
		}
		current = camera;
		if (camera) {
			free.setAttribute("aria-pressed", String(camera.freeCam));
			select.value = camera.followingDirector ? "" : camera.activeCamera;
		}
		status.textContent = stage.message;
		const stats = stage.sample();
		const equivalent = stage.status?.equivalentVideoKbps;
		rate.textContent = stage.ready ? `${(stats.stateKbps + stats.mediaKbps).toFixed(1)} kbps` : "—";
		video.textContent = equivalent === undefined ? "—" : `${equivalent.toFixed(0)} kbps`;
		assets.textContent = camera ? `${(stats.assetBytes / 1e6).toFixed(2)} MB` : "—";
	};
	select.onchange = () => {
		stage.camera?.selectCamera(select.value || undefined);
		refresh();
	};
	free.onclick = () => {
		stage.camera?.setFreeCam(!stage.camera.freeCam);
		if (stage.camera?.freeCam) canvas.focus({ preventScroll: true });
		refresh();
	};
	refresh();
	const timer = window.setInterval(refresh, 250);
	return {
		stage,
		close() {
			window.clearInterval(timer);
			observer.disconnect();
			effects.close();
			stage.close();
		},
	};
}
