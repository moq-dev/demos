import type { Effect } from "@moq/signals";
import { MAX_POINTS, type Scan, STRIDE } from "./scan.ts";

export const ramps = ["Depth", "Intensity", "Class"] as const;
const SLOTS = 4;
const SLOT_BYTES = MAX_POINTS * STRIDE;

type HistoryEntry = { scan: Scan; slot: number };

const vertex = `#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec4 sampleColor;
uniform vec3 lower, upper, origin;
uniform float yaw, orbit, tilt, distanceToEye, fade;
uniform int mode, pass;
out vec3 color;

mat2 turn(float angle) {
    float c = cos(angle), s = sin(angle);
    return mat2(c,s,-s,c);
}
void main() {
    vec3 p;
    if(pass==0) {
        p = mix(lower,upper,position) - origin;
        p.xz = turn(yaw) * p.xz;
        float d = sampleColor.g;
        float value = mode==0 ? 1.-smoothstep(.03,.63,d) : sampleColor.a;
        vec3 cold = vec3(.21,.41,.94), aqua = vec3(.16,.92,1.), gold = vec3(1.,.74,.21);
        color = mix(mix(cold,aqua,smoothstep(0.,.62,value)),gold,smoothstep(.62,1.,value));
        if(mode==2) color = sampleColor.b > .006 ? gold : sampleColor.b > .002 ? aqua : cold;
        color *= fade * (.32 + .78*smoothstep(.0,.08,sampleColor.r));
        gl_PointSize = clamp(8. - 10.*d, 3.5, 8.);
    } else if(pass==1) {
        // Range rings every five metres, attached to the chassis.
        float a = float(gl_VertexID % 129) * 6.283185 / 128.;
        float r = float(1+gl_VertexID / 129)*5.;
        p = vec3(r*sin(a),-origin.y,r*cos(a));
        color = vec3(.08,.24,.33);
    } else {
        const vec3 corners[8] = vec3[8](
            vec3(-.62,-1.25,-.88),vec3(.62,-1.25,-.88),vec3(.62,-1.25,.88),vec3(-.62,-1.25,.88),
            vec3(-.62,-.37,-.88),vec3(.62,-.37,-.88),vec3(.62,-.37,.88),vec3(-.62,-.37,.88));
        const int edges[24]=int[24](0,1,1,2,2,3,3,0,4,5,5,6,6,7,7,4,0,4,1,5,2,6,3,7);
        const vec3 arrow[3]=vec3[3](vec3(-.43,-.35,.48),vec3(.43,-.35,.48),vec3(0.,-.35,-.72));
        p = pass==2 ? corners[edges[gl_VertexID]] : arrow[gl_VertexID];
        color = pass==2 ? vec3(.61,.96,1.) : vec3(.11,1.,.71);
    }
    p.z += 3.6;
    p.xz = turn(orbit)*p.xz;
    p.yz = turn(tilt)*p.yz;
    float depth = distanceToEye-p.z;
    gl_Position = vec4(p.x*1.03,p.y*1.83,1.002*depth-.2,depth);
}`;

const fragment = `#version 300 es
precision highp float;
in vec3 color;
uniform highp int pass;
out vec4 pixel;
void main() {
    if(pass==0 && length(gl_PointCoord-.5)>.5) discard;
    pixel=vec4(color,1.);
}`;

function renderer(gl: WebGL2RenderingContext) {
	const program = gl.createProgram();
	if (!program) throw new Error("WebGL unavailable");
	try {
		for (const [type, source] of [
			[gl.VERTEX_SHADER, vertex],
			[gl.FRAGMENT_SHADER, fragment],
		] as const) {
			const shader = gl.createShader(type);
			if (!shader) throw new Error("WebGL unavailable");
			gl.shaderSource(shader, source);
			gl.compileShader(shader);
			if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
				const log = gl.getShaderInfoLog(shader);
				gl.deleteShader(shader);
				throw new Error(log || "shader");
			}
			gl.attachShader(program, shader);
			gl.deleteShader(shader);
		}
		gl.linkProgram(program);
		if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "link");
		const buffer = gl.createBuffer();
		if (!buffer) throw new Error("WebGL unavailable");
		const uniforms = {
			origin: gl.getUniformLocation(program, "origin"),
			yaw: gl.getUniformLocation(program, "yaw"),
			orbit: gl.getUniformLocation(program, "orbit"),
			tilt: gl.getUniformLocation(program, "tilt"),
			distanceToEye: gl.getUniformLocation(program, "distanceToEye"),
			mode: gl.getUniformLocation(program, "mode"),
			pass: gl.getUniformLocation(program, "pass"),
			fade: gl.getUniformLocation(program, "fade"),
			lower: gl.getUniformLocation(program, "lower"),
			upper: gl.getUniformLocation(program, "upper"),
		};
		gl.clearColor(0.018, 0.052, 0.105, 1);
		gl.enable(gl.DEPTH_TEST);
		gl.useProgram(program);
		gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
		gl.bufferData(gl.ARRAY_BUFFER, SLOTS * SLOT_BYTES, gl.DYNAMIC_DRAW);
		gl.vertexAttribPointer(0, 3, gl.UNSIGNED_SHORT, true, STRIDE, 0);
		gl.vertexAttribPointer(1, 4, gl.UNSIGNED_BYTE, true, STRIDE, 6);
		return {
			close() {
				gl.deleteBuffer(buffer);
				gl.deleteProgram(program);
			},
			upload(slot: number, vertices: Uint8Array) {
				if (!vertices.byteLength) return;
				const data = vertices.byteLength > SLOT_BYTES ? vertices.subarray(0, SLOT_BYTES) : vertices;
				gl.bufferSubData(gl.ARRAY_BUFFER, slot * SLOT_BYTES, data);
			},
			draw(history: readonly HistoryEntry[], orbit: number, tilt: number, zoom: number, mode: number) {
				gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
				const current = history[0]?.scan;
				if (!current) return;
				gl.uniform3fv(uniforms.origin, current.origin);
				gl.uniform1f(uniforms.yaw, current.yaw);
				gl.uniform1f(uniforms.orbit, orbit);
				gl.uniform1f(uniforms.tilt, tilt);
				gl.uniform1f(uniforms.distanceToEye, zoom);
				gl.uniform1i(uniforms.mode, mode);
				gl.uniform1i(uniforms.pass, 1);
				for (let i = 0; i < 6; i++) gl.drawArrays(gl.LINE_STRIP, 129 * i, 129);
				gl.uniform1i(uniforms.pass, 0);
				gl.enableVertexAttribArray(0);
				gl.enableVertexAttribArray(1);
				for (let i = 0; i < history.length; i++) {
					const { scan, slot } = history[i];
					gl.uniform1f(uniforms.fade, 1 - 0.12 * i);
					gl.uniform3fv(uniforms.lower, scan.min);
					gl.uniform3fv(uniforms.upper, scan.max);
					gl.drawArrays(gl.POINTS, slot * MAX_POINTS, Math.min(scan.count, MAX_POINTS));
				}
				gl.disableVertexAttribArray(0);
				gl.disableVertexAttribArray(1);
				gl.uniform1i(uniforms.pass, 2);
				gl.drawArrays(gl.LINES, 0, 24);
				gl.uniform1i(uniforms.pass, 3);
				gl.drawArrays(gl.TRIANGLES, 0, 3);
			},
		};
	} catch (error) {
		gl.deleteProgram(program);
		throw error;
	}
}

/** Demand owns this view. Redraws coalesce to at most one frame per vsync and park at 0 Hz when idle. */
export class Cloud {
	#history: HistoryEntry[] = [];
	#nextSlot = 0;
	#renderer?: ReturnType<typeof renderer>;
	#drag?: { id: number; x: number; y: number };
	#effect: Effect;
	#init: () => void;
	#orbit = 0;
	#tilt = 0.45;
	#zoom = 12;
	#mode = 0;
	#dirty = false;
	#pending = false;
	constructor(
		effect: Effect,
		canvas: HTMLCanvasElement,
		input: HTMLCanvasElement,
		compact: boolean,
		report: (text: string) => void,
	) {
		this.#effect = effect;
		const init = () => {
			this.#renderer?.close();
			this.#renderer = undefined;
			const gl = canvas.getContext("webgl2", { alpha: false, antialias: true });
			if (!gl) {
				report("WebGL2 unavailable");
				return;
			}
			if (gl.isContextLost()) {
				report("Restoring LiDAR…");
				return;
			}
			try {
				this.#renderer = renderer(gl);
			} catch (error) {
				report(
					gl.isContextLost()
						? "Restoring LiDAR…"
						: error instanceof Error && error.message
							? `LiDAR unavailable: ${error.message}`
							: "WebGL2 unavailable",
				);
				return;
			}
			for (const entry of this.#history) this.#renderer.upload(entry.slot, entry.scan.vertices);
			report("");
			this.#dirty = false;
			this.#draw();
		};
		this.#init = init;
		effect.event(canvas, "webglcontextlost", () => {
			this.#renderer = undefined;
			this.#dirty = false;
			report("Restoring LiDAR…");
		});
		effect.event(canvas, "webglcontextrestored", init);
		effect.cleanup(() => {
			this.#pending = false;
			this.#dirty = false;
			this.#renderer?.close();
		});
		// The first pointer on the view orbits until it lifts, even if another finger already holds a driving control.
		// Positions, since iOS Safari may not report movementX and movementY for touch.
		effect.event(input, "pointerdown", (e) => {
			if (canvas.hidden || e.button !== 0 || this.#drag) return;
			try {
				input.setPointerCapture(e.pointerId);
			} catch {
				// Synthetic events or non-capturable pointers have no active pointer.
			}
			this.#drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
		});
		for (const type of ["pointerup", "pointercancel", "lostpointercapture"] as const) {
			effect.event(input, type, (e) => {
				if (e.pointerId === this.#drag?.id) this.#drag = undefined;
			});
		}
		effect.event(input, "pointermove", (e) => {
			if (canvas.hidden || e.pointerId !== this.#drag?.id) return;
			const x = e.clientX - this.#drag.x;
			const y = e.clientY - this.#drag.y;
			this.#drag.x = e.clientX;
			this.#drag.y = e.clientY;
			if (!input.clientHeight) return;
			const scale = 3 / input.clientHeight;
			this.#orbit += x * scale;
			this.#tilt = Math.min(1.52, Math.max(0.1, this.#tilt + y * scale));
			this.#schedule();
		});
		effect.event(
			input,
			"wheel",
			(e) => {
				if (canvas.hidden || !input.clientHeight || (compact && !input.matches(":focus"))) return;
				e.preventDefault();
				this.#zoom = Math.max(6, Math.min(40, this.#zoom + e.deltaY * 0.015));
				this.#schedule();
			},
			{ passive: false },
		);
		effect.event(input, "dblclick", () => {
			if (!canvas.hidden) this.reset();
		});
		init();
	}
	clear() {
		this.#history = [];
		this.#nextSlot = 0;
		this.#drag = undefined;
		this.#dirty = false;
		this.#draw();
	}
	restore() {
		if (!this.#renderer) this.#init();
	}
	reset() {
		this.#orbit = 0;
		this.#tilt = 0.45;
		this.#zoom = 12;
		this.#schedule();
	}
	shade(mode: number) {
		this.#mode = mode;
		this.#schedule();
	}
	push(scan: Scan) {
		const slot = this.#nextSlot;
		this.#nextSlot = (slot + 1) % SLOTS;
		this.#renderer?.upload(slot, scan.vertices);
		this.#history = [
			{ scan, slot },
			...this.#history.filter((entry) => scan.timestamp - entry.scan.timestamp <= 250000n),
		].slice(0, SLOTS);
		this.#schedule();
	}
	#schedule() {
		this.#dirty = true;
		if (this.#pending || !this.#renderer) return;
		this.#pending = true;
		this.#effect.animate(() => {
			this.#pending = false;
			if (!this.#dirty) return;
			this.#dirty = false;
			this.#draw();
		});
	}
	#draw() {
		this.#renderer?.draw(this.#history, this.#orbit, this.#tilt, this.#zoom, this.#mode);
	}
}
