import { Duration } from "@moq/clock";
import { Signals } from "@moq/net";
import * as THREE from "three";
import { TransformControls } from "three/addons/controls/TransformControls.js";
import type { Stage } from "./embed.ts";
import type { StageRenderer } from "./renderer.ts";
import type { Phase, Teleop } from "./teleop.ts";

// Farther than this between press and release is an orbit, not a click.
const CLICK_PX = 5;

export function option(value: string, label: string) {
	const o = document.createElement("option");
	o.value = value;
	o.textContent = label;
	return o;
}

/** The draggable IK target, drawn in one renderer's scene. */
class TargetGizmo {
	readonly #controls: TransformControls;
	readonly #marker = new THREE.Mesh(
		new THREE.SphereGeometry(0.02),
		new THREE.MeshBasicMaterial({ color: 0xffc14a, depthTest: false, transparent: true }),
	);
	readonly controller;
	used = false;

	constructor(
		readonly renderer: StageRenderer,
		readonly canvas: HTMLCanvasElement,
		readonly teleop: Teleop,
	) {
		this.controller = renderer.controller;
		this.#marker.renderOrder = 1;
		this.#controls = new TransformControls(renderer.camera, canvas);
		this.#controls.size = 0.7;
		this.#controls.addEventListener("dragging-changed", ({ value }) => {
			renderer.orbitEnabled = !value;
			if (value) this.used = true;
		});
		this.#controls.addEventListener("objectChange", () => {
			const target = teleop.moveTarget(this.#marker.position.toArray());
			if (target) this.#marker.position.set(...target);
		});
		// Covers hovering, dragging and enabling.
		this.#controls.addEventListener("change", () => renderer.invalidate());
		this.#controls.attach(this.#marker);
		renderer.scene.add(this.#marker, this.#controls.getHelper());
		renderer.invalidate();
	}

	update() {
		const target = this.teleop.target;
		const { position } = this.#marker;
		if (target && !this.#controls.dragging && target.some((value, axis) => value !== position.getComponent(axis))) {
			position.set(...target);
			this.renderer.invalidate();
		}
		const enabled = this.controller.ready && !this.teleop.stopping && !this.teleop.estopped;
		if (!enabled && this.#controls.dragging) this.#controls.dragging = false;
		this.#controls.enabled = enabled;
		// OrbitControls restores touch scrolling when free view ends.
		this.canvas.style.touchAction = "none";
	}

	close(freeCam: boolean) {
		this.#controls.dispose();
		this.#controls.getHelper().removeFromParent();
		this.#marker.removeFromParent();
		this.#marker.geometry.dispose();
		this.#marker.material.dispose();
		this.renderer.orbitEnabled = true;
		this.renderer.invalidate();
		if (freeCam) this.canvas.style.touchAction = "none";
	}
}

export function leaseText(phase: Phase, owner: string | undefined): string {
	switch (phase) {
		case "unavailable":
			return "Waiting for robot status…";
		case "available":
			return "Autonomous. Free to pilot.";
		case "claiming":
			return "Requesting control…";
		case "piloting":
			return "You are piloting";
		case "spectating":
			return `Spectating. ${owner} is piloting.`;
	}
}

/** Wire the robot panel, viewport gizmo, keyboard and gamepads to a stage's teleop. */
export function mountTeleop(root: ParentNode, canvas: HTMLCanvasElement, stage: Stage) {
	const { teleop } = stage;
	function find<T extends HTMLElement>(selector: string): T {
		const element = root.querySelector<T>(selector);
		if (!element) throw new Error(`Incomplete Stage template: ${selector}`);
		return element;
	}
	const panel = find(".teleop");
	const select = find<HTMLSelectElement>("#robot");
	const lease = find("#lease");
	const alert = find("#alert");
	const hint = find("#hint");
	const latency = find("#latency");
	const rtt = find("#rtt");
	const button = (id: string, press: () => void) => {
		const element = find<HTMLButtonElement>(`#${id}`);
		element.onclick = () => {
			press();
			// Drive keys are read from the canvas.
			if (teleop.holding) canvas.focus({ preventScroll: true });
			refresh();
		};
		return element;
	};
	const claim = button("claim", () => teleop.claim());
	const gripper = button("gripper", () => teleop.setGripper(!teleop.gripper));
	const respawn = button("respawn", () => teleop.respawn());
	const release = button("release", () => teleop.release());
	const estop = button("estop", () => teleop.estop());
	const resume = button("resume", () => teleop.resume());

	let options = "";
	// Write only changes, so live regions announce each state once.
	const text = (element: HTMLElement, value: string) => {
		if (element.textContent !== value) element.textContent = value;
	};
	function refresh() {
		const { robots, robot, phase, holding, stopping, estopped } = teleop;
		panel.hidden = !robots.size;
		panel.dataset.phase = phase;
		const listed = JSON.stringify([...robots.values()].map(({ agentId, name }) => [agentId, name]));
		if (listed !== options) {
			options = listed;
			select.replaceChildren(
				option("", "Choose a robot"),
				...[...robots.values()].map(({ agentId, name }) => option(agentId, name || agentId)),
			);
		}
		if (select.value !== (robot?.agentId ?? "")) select.value = robot?.agentId ?? "";
		text(lease, robot ? leaseText(phase, teleop.owner) : "");
		const stop = estopped ? "E-stopped" : stopping ? "Stopping…" : "";
		text(alert, robot ? stop || (teleop.workspaceClamped ? "Workspace limit reached" : "") : "");
		const arm = robot?.kind === "ik_target";
		text(
			hint,
			!robot
				? "Pick one here or click it in the scene."
				: phase === "spectating" || phase === "unavailable"
					? ""
					: arm
						? "Drag the target to move the arm."
						: holding
							? "Drive with WASD, arrow keys or a gamepad."
							: "",
		);
		claim.hidden = phase !== "available";
		claim.disabled = !stage.ready;
		gripper.hidden = !holding || !arm;
		gripper.disabled = stopping || estopped;
		text(gripper, teleop.gripper ? "Open gripper" : "Close gripper");
		respawn.hidden = release.hidden = latency.hidden = !holding;
		const stopped = holding && (stopping || estopped);
		resume.hidden = !stopped;
		resume.disabled = !stage.ready;
		estop.hidden = stopped || (!holding && phase !== "available");
		text(rtt, teleop.rttMs === undefined ? "—" : `${teleop.rttMs.toFixed(1)} ms`);
		if (drawn !== stage.renderer) {
			if (drawn) drawn.onDraw = undefined;
			drawn = stage.renderer;
			if (drawn) drawn.onDraw = syncGizmo;
		}
		syncGizmo();
		if (raf === undefined) pollGamepads();
	}

	const events = new AbortController();
	const { signal } = events;
	let gizmo: TargetGizmo | undefined;
	function dropGizmo() {
		gizmo?.close(!!stage.camera?.freeCam);
		gizmo = undefined;
	}
	select.onchange = () => {
		teleop.select(select.value || undefined);
		refresh();
	};
	let pressed: { id: number; x: number; y: number } | undefined;
	canvas.addEventListener(
		"pointerdown",
		(event) => {
			pressed = event.isPrimary && event.button === 0 ? { id: event.pointerId, x: event.x, y: event.y } : undefined;
			if (gizmo) gizmo.used = false;
		},
		// Run before the gizmo's own listener.
		{ signal, capture: true },
	);
	canvas.addEventListener(
		"pointerup",
		(event) => {
			const start = pressed;
			pressed = undefined;
			if (!start || start.id !== event.pointerId || gizmo?.used) return;
			if (Math.hypot(event.x - start.x, event.y - start.y) > CLICK_PX) return;
			const rect = canvas.getBoundingClientRect();
			if (!rect.width || !rect.height) return;
			const x = (2 * (event.clientX - rect.left)) / rect.width - 1;
			const y = 1 - (2 * (event.clientY - rect.top)) / rect.height;
			teleop.selectEntity(stage.renderer?.findEntityAt(x, y));
			refresh();
		},
		{ signal },
	);
	canvas.addEventListener(
		"keydown",
		(event) => {
			if (event.ctrlKey || event.metaKey || event.altKey) return;
			if (teleop.press(event.code, event.repeat)) event.preventDefault();
		},
		{ signal },
	);
	canvas.addEventListener("keyup", (event) => teleop.releaseKey(event.code), { signal });
	canvas.addEventListener("blur", () => teleop.neutral(), { signal });
	// A full-page stage keeps playing in a hidden tab, but nobody is watching the robot.
	document.addEventListener("visibilitychange", () => document.hidden && teleop.release(), { signal });

	// Each draw places the gizmo at the tool's current pose. `refresh` covers a scene at rest.
	let drawn: StageRenderer | undefined;
	function syncGizmo() {
		const { renderer } = stage;
		const { robot, phase } = teleop;
		const wanted =
			renderer && robot?.kind === "ik_target" && phase !== "spectating" && phase !== "unavailable"
				? renderer
				: undefined;
		if (gizmo?.controller !== wanted?.controller) {
			dropGizmo();
			if (wanted) gizmo = new TargetGizmo(wanted, canvas, teleop);
		}
		gizmo?.update();
	}

	// Gamepads report no events, so poll while one drives. `refresh` notices it connecting.
	let raf: number | undefined;
	function pollGamepads() {
		raf = undefined;
		if (!teleop.holding || teleop.robot?.kind !== "drive" || !canvas.matches(":focus")) return;
		const pads = navigator.getGamepads?.() ?? [];
		teleop.pollGamepads(pads);
		if (pads.some((pad) => pad?.connected)) raf = requestAnimationFrame(pollGamepads);
	}
	refresh();
	const effects = new Signals.Effect();
	effects.interval(refresh, Duration.millis(100));
	return {
		close() {
			effects.close();
			if (raf !== undefined) cancelAnimationFrame(raf);
			events.abort();
			if (drawn) drawn.onDraw = undefined;
			dropGizmo();
			teleop.release();
		},
	};
}
