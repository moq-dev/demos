import type * as Moq from "@moq/net";
import { formatBitrate } from "@moq-demos/ui";
import type { Stage } from "@moq-demos/ui/embed";
import type { Camera } from "./camera.ts";
import { controls } from "./controls.ts";
import { PointCloud } from "./embed.ts";
import { radar } from "./radar.ts";
import { Renderer, SHADING } from "./renderer.ts";
import template from "./view.html?raw";

export function mount({ root, connection }: Stage, broadcast: Moq.Signals.Getter<Moq.Path.Valid>) {
	const content = document.createElement("template");
	content.innerHTML = template;
	root.append(content.content);
	function find<T extends Element = HTMLElement>(selector: string) {
		const element = root.querySelector<T>(selector);
		if (!element) throw new Error(`Missing ${selector}`);
		return element;
	}
	const canvas = find<HTMLCanvasElement>("canvas");
	const notice = find(".notice");
	const message = find(".notice span");
	const hud = find(".hud");
	const orbit = find("#orbit");
	const color = find("#color");
	const live = find(".live");
	const count = find("#count");
	const fine = find("#fine");
	const coarse = find("#coarse");
	const points = find("#points");
	const rate = find("#rate");
	const saved = find("#saved");
	const map = find<SVGSVGElement>("#radar");
	const lifetime = new AbortController();
	let stop: (() => void) | undefined;
	const gl = canvas.getContext("webgl2", { antialias: true });

	function start() {
		let renderer: Renderer;
		try {
			if (!gl) throw new Error("No WebGL2 context");
			renderer = new Renderer(gl);
		} catch {
			message.textContent = "WebGL2 unavailable";
			return;
		}

		const cloud = new PointCloud(connection, broadcast.peek());
		const unwatch = broadcast.subscribe((path) => cloud.broadcast.set(path));
		const input = new AbortController();
		const { signal } = input;
		const step = controls(canvas, () => cloud.scene?.camera, signal);
		let mode = 0;
		color.textContent = SHADING[mode];
		color.addEventListener(
			"click",
			() => {
				mode = (mode + 1) % SHADING.length;
				color.textContent = SHADING[mode];
			},
			{ signal },
		);
		orbit.addEventListener(
			"click",
			() => {
				const camera = cloud.scene?.camera;
				if (camera) camera.auto = !camera.auto;
			},
			{ signal },
		);
		find("#reset").addEventListener("click", () => cloud.scene?.camera.reset(), { signal });
		let previous = 0;
		let refresh = 0;
		let request = 0;
		let scene: PointCloud["scene"];
		let camera: Camera | undefined;
		let drawMap: ReturnType<typeof radar> | undefined;
		function animate(now: number) {
			if (scene !== cloud.scene) {
				scene = cloud.scene;
				if (!scene) renderer.draw(undefined);
				canvas.classList.toggle("interactive", !!scene);
				if (scene && camera !== scene.camera) {
					camera = scene.camera;
					camera.auto = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
				}
				drawMap = scene && radar(map, scene.tiles);
				refresh = 0;
			}
			step(Math.min((now - previous) / 1000, 0.1));
			previous = now;
			const ratio = Math.min(window.devicePixelRatio, 2);
			const width = Math.max(1, Math.round(canvas.clientWidth * ratio));
			const height = Math.max(1, Math.round(canvas.clientHeight * ratio));
			if (canvas.width !== width || canvas.height !== height) {
				canvas.width = width;
				canvas.height = height;
			}
			const aspect = width / height;
			cloud.update(aspect, now);
			if (scene) renderer.draw(scene, SHADING[mode]);
			if (now >= refresh) {
				refresh = now + 100;
				const status = cloud.message;
				hud.hidden = !scene;
				notice.hidden = !status;
				if (message.textContent !== status) message.textContent = status;
				if (scene) {
					const { tiles, camera } = scene;
					const stats = tiles.stats;
					count.textContent = `${tiles.active.size} / ${tiles.manifest.tiles.length}`;
					fine.textContent = `${stats.fine} fine`;
					coarse.textContent = `${stats.coarse} coarse`;
					points.textContent = `${Math.round(stats.pointsPerSecond / 1000)}k pts/s`;
					rate.textContent = formatBitrate(stats.bitsPerSecond);
					saved.textContent = `~${Math.round(stats.saved * 100)}% saved`;
					live.textContent = status ? "MoQ" : "Live";
					orbit.setAttribute("aria-pressed", String(camera.auto));
					drawMap?.(camera, aspect);
				}
			}
			request = requestAnimationFrame(animate);
		}
		request = requestAnimationFrame(animate);
		stop = () => {
			cancelAnimationFrame(request);
			input.abort();
			unwatch();
			cloud.close();
			renderer.close();
			stop = undefined;
		};
	}

	canvas.addEventListener(
		"webglcontextlost",
		(event) => {
			event.preventDefault();
			stop?.();
			canvas.classList.remove("interactive");
			hud.hidden = true;
			notice.hidden = false;
			message.textContent = "Graphics interrupted";
		},
		{ signal: lifetime.signal },
	);
	canvas.addEventListener("webglcontextrestored", start, { signal: lifetime.signal });
	start();
	return () => {
		lifetime.abort();
		stop?.();
		// The embed base replaces the canvas on resume. Free this context before that.
		gl?.getExtension("WEBGL_lose_context")?.loseContext();
	};
}
