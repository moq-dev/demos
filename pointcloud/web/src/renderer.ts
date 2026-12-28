import type { Camera } from "./camera.ts";
import type { Tiles } from "./tiles.ts";
import { type Frame, STRIDE, type Tile } from "./wire.ts";

export const SHADING = ["RGB", "Depth", "Intensity"] as const;

const vertex = `#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec4 sampleColor;
uniform mat4 matrix;
uniform vec3 lower, upper;
uniform float size, span;
uniform int mode;
out vec3 color;
void main() {
	gl_Position = matrix * vec4(mix(lower, upper, position), 1.);
	float depth = max(gl_Position.w / span, 0.001);
	float intensity = sampleColor.a;
	vec3 cold = vec3(.13, .34, .68);
	vec3 aqua = vec3(.25, .93, 1.);
	vec3 gold = vec3(1., .73, .22);
	float value = mode == 1 ? 1. - smoothstep(.04, 1.05, depth) : intensity;
	vec3 ramp = mix(mix(cold, aqua, smoothstep(0., .62, value)), gold, smoothstep(.62, 1., value));
	color = mode == 0 ? sampleColor.rgb * (1.05 + .55 * intensity) : ramp;
	color *= 1. - .36 * smoothstep(.25, 1.5, depth);
	gl_PointSize = clamp(size / depth, 1.45, 6.5) * (1. + .22 * intensity);
}`;

const fragment = `#version 300 es
precision highp float;
in vec3 color;
out vec4 pixel;
void main() {
	vec2 p = gl_PointCoord * 2. - 1.;
	float r = dot(p,p);
	if (r > 1.) discard;
	pixel = vec4(color * (1.06 - .2*r), 1.);
}`;

function link(gl: WebGL2RenderingContext) {
	const program = gl.createProgram();
	if (!program) throw new Error("WebGL program unavailable");
	for (const [type, source] of [
		[gl.VERTEX_SHADER, vertex],
		[gl.FRAGMENT_SHADER, fragment],
	] as const) {
		const shader = gl.createShader(type);
		if (!shader) throw new Error("WebGL shader unavailable");
		gl.shaderSource(shader, source);
		gl.compileShader(shader);
		gl.attachShader(program, shader);
		gl.deleteShader(shader);
	}
	gl.linkProgram(program);
	if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
		const error = gl.getProgramInfoLog(program);
		gl.deleteProgram(program);
		throw new Error(error ?? "Cannot link point shaders");
	}
	return program;
}

/** Upload only newly arrived frames. Orbiting reuses the same packed vertex buffers. */
export class Renderer {
	#gl: WebGL2RenderingContext;
	#program: WebGLProgram;
	#buffers = new Map<Tile, { buffer: WebGLBuffer; frame: Frame }>();
	#matrix;
	#span;
	#mode;
	#size;
	#lower;
	#upper;

	constructor(gl: WebGL2RenderingContext) {
		this.#gl = gl;
		const program = link(gl);
		this.#program = program;
		this.#matrix = gl.getUniformLocation(program, "matrix");
		this.#span = gl.getUniformLocation(program, "span");
		this.#mode = gl.getUniformLocation(program, "mode");
		this.#size = gl.getUniformLocation(program, "size");
		this.#lower = gl.getUniformLocation(program, "lower");
		this.#upper = gl.getUniformLocation(program, "upper");
		gl.enable(gl.DEPTH_TEST);
		gl.enableVertexAttribArray(0);
		gl.enableVertexAttribArray(1);
		gl.useProgram(program);
	}

	draw(scene: { camera: Camera; tiles: Tiles } | undefined, mode: (typeof SHADING)[number] = "RGB") {
		const gl = this.#gl;
		gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
		gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
		for (const [tile, entry] of this.#buffers) {
			if (!scene?.tiles.active.get(tile)?.frame) {
				gl.deleteBuffer(entry.buffer);
				this.#buffers.delete(tile);
			}
		}
		if (!scene) return;
		gl.uniformMatrix4fv(this.#matrix, false, scene.camera.matrix);
		gl.uniform1f(this.#span, scene.camera.span);
		gl.uniform1i(this.#mode, SHADING.indexOf(mode));
		for (const [tile, { frame }] of scene.tiles.active) {
			if (!frame) continue;
			const entry = this.#buffers.get(tile);
			const buffer = entry?.buffer ?? gl.createBuffer();
			if (!buffer) continue;
			gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
			if (frame !== entry?.frame) {
				gl.bufferData(gl.ARRAY_BUFFER, frame.vertices, gl.DYNAMIC_DRAW);
				this.#buffers.set(tile, { frame, buffer });
			}
			gl.vertexAttribPointer(0, 3, gl.UNSIGNED_SHORT, true, STRIDE, 0);
			gl.vertexAttribPointer(1, 4, gl.UNSIGNED_BYTE, true, STRIDE, 6);
			gl.uniform3fv(this.#lower, tile.min);
			gl.uniform3fv(this.#upper, tile.max);
			gl.uniform1f(this.#size, (gl.drawingBufferHeight / 480) * (frame.lod === "coarse" ? 1.8 : 1.1));
			gl.drawArrays(gl.POINTS, 0, frame.count);
		}
	}

	close() {
		for (const { buffer } of this.#buffers.values()) this.#gl.deleteBuffer(buffer);
		this.#buffers.clear();
		this.#gl.deleteProgram(this.#program);
	}
}
