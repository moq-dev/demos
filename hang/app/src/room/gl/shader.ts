import type { Broadcast } from "../broadcast";
import type { Camera } from "./camera";
import type { GLContext } from "./context";
import { Meshes } from "./mesh";
import tileVertSource from "./tile.vert";

/** Shared vertex program, meshes, and placement/wobble uniforms for every tile renderer. */
export class TileShader {
	readonly program: Shader;
	#context: GLContext;
	#meshes: Meshes;
	#projectionVersion = -1;
	#u_projection: WebGLUniformLocation;
	#u_bounds: WebGLUniformLocation;
	#u_depth: WebGLUniformLocation;
	#u_inset: WebGLUniformLocation;
	#u_radius: WebGLUniformLocation;
	#u_size: WebGLUniformLocation;
	#u_opacity: WebGLUniformLocation;
	#u_dragPoint: WebGLUniformLocation;
	#u_velocity: WebGLUniformLocation;
	#u_zoomDeform: WebGLUniformLocation;
	#u_zoomCenter: WebGLUniformLocation;

	constructor(context: GLContext, fragmentSource: string) {
		this.#context = context;
		this.program = new Shader(context.gl, tileVertSource, fragmentSource);
		try {
			this.#u_projection = this.program.uniform("u_projection");
			this.#u_bounds = this.program.uniform("u_bounds");
			this.#u_depth = this.program.uniform("u_depth");
			this.#u_inset = this.program.uniform("u_inset");
			this.#u_radius = this.program.uniform("u_radius");
			this.#u_size = this.program.uniform("u_size");
			this.#u_opacity = this.program.uniform("u_opacity");
			this.#u_dragPoint = this.program.uniform("u_dragPoint");
			this.#u_velocity = this.program.uniform("u_velocity");
			this.#u_zoomDeform = this.program.uniform("u_zoomDeform");
			this.#u_zoomCenter = this.program.uniform("u_zoomCenter");
			this.#meshes = new Meshes(context, this.program.createAttribute("a_position"));
		} catch (error) {
			this.program.close();
			throw error;
		}
	}

	/** Activate the program if needed and upload the shared tile placement, opacity, and wobble uniforms. */
	begin(
		broadcast: Broadcast,
		camera: Camera,
		maxZ: number,
		props: { expand?: number; depthOffset?: number; opacity?: number; ringInset?: number } = {},
	) {
		const bounds = broadcast.bounds.peek();
		const expand = props.expand ?? 0;
		const width = bounds.size.x + expand * 2;
		const height = bounds.size.y + expand * 2;

		const gl = this.program.gl;
		this.#context.useProgram(this.program.program);
		if (this.#projectionVersion !== camera.version) {
			gl.uniformMatrix4fv(this.#u_projection, false, camera.projection);
			this.#projectionVersion = camera.version;
		}
		gl.uniform4f(this.#u_bounds, bounds.position.x - expand, bounds.position.y - expand, width, height);
		gl.uniform1f(this.#u_depth, camera.zToDepth(broadcast.z.peek(), maxZ) + (props.depthOffset ?? 0));
		if (props.ringInset !== undefined && !broadcast.deform.active) {
			const insetX = width > 0 ? Math.min(props.ringInset / width, 0.5) : 0.5;
			const insetY = height > 0 ? Math.min(props.ringInset / height, 0.5) : 0.5;
			gl.uniform2f(this.#u_inset, insetX, insetY);
		}
		gl.uniform1f(this.#u_radius, broadcast.border);
		gl.uniform2f(this.#u_size, width, height);
		gl.uniform1f(this.#u_opacity, props.opacity ?? broadcast.opacity);

		const dragPoint = broadcast.dragPoint.peek();
		const zoomCenter = broadcast.zoomCenter.peek();
		const deform = broadcast.deform;
		gl.uniform2f(this.#u_dragPoint, dragPoint.x, dragPoint.y);
		gl.uniform2f(this.#u_velocity, deform.velocity.x, deform.velocity.y);
		gl.uniform1f(this.#u_zoomDeform, deform.zoom);
		gl.uniform2f(this.#u_zoomCenter, zoomCenter.x, zoomCenter.y);
	}

	/** Draw the tile using the subdivided grid while wobbling and the plain quad otherwise. */
	draw(broadcast: Broadcast) {
		this.#meshes.draw(broadcast.deform.active);
	}

	/** Draw the tile using the subdivided grid while wobbling and the hollow ring otherwise. */
	drawRing(broadcast: Broadcast) {
		this.#meshes.drawRing(broadcast.deform.active);
	}

	close() {
		this.#meshes.close();
		this.program.close();
	}
}

// A compiled and linked shader program.
export class Shader {
	gl: WebGL2RenderingContext;
	program: WebGLProgram;

	constructor(gl: WebGL2RenderingContext, vertexSource: string, fragmentSource: string) {
		this.gl = gl;

		const vertexShader = this.#compileShader(gl.VERTEX_SHADER, vertexSource);
		let fragmentShader: WebGLShader | undefined;
		let program: WebGLProgram | null = null;
		try {
			fragmentShader = this.#compileShader(gl.FRAGMENT_SHADER, fragmentSource);
			program = gl.createProgram();
			if (!program) throw new Error("Failed to create shader program");

			gl.attachShader(program, vertexShader);
			gl.attachShader(program, fragmentShader);
			gl.linkProgram(program);
			if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
				throw new Error(`Shader program link failed: ${gl.getProgramInfoLog(program)}`);
			}
			this.program = program;
		} catch (error) {
			if (program) gl.deleteProgram(program);
			throw error;
		} finally {
			gl.deleteShader(vertexShader);
			if (fragmentShader) gl.deleteShader(fragmentShader);
		}
	}

	#compileShader(type: number, source: string): WebGLShader {
		const gl = this.gl;
		const shader = gl.createShader(type);
		if (!shader) {
			throw new Error("Failed to create shader");
		}

		gl.shaderSource(shader, source);
		gl.compileShader(shader);

		if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
			const info = gl.getShaderInfoLog(shader);
			gl.deleteShader(shader);
			throw new Error(`Shader compilation failed: ${info}`);
		}

		return shader;
	}

	use() {
		this.gl.useProgram(this.program);
	}

	/** The location of the uniform `name`. */
	uniform(name: string): WebGLUniformLocation {
		const loc = this.gl.getUniformLocation(this.program, name);
		if (!loc) {
			throw new Error(`Uniform ${name} not found`);
		}
		return loc;
	}

	#getAttribute(name: string): number {
		const loc = this.gl.getAttribLocation(this.program, name);
		if (loc === -1) {
			throw new Error(`Attribute ${name} not found`);
		}
		return loc;
	}

	/** The location of the vertex attribute `name`. */
	createAttribute(name: string): number {
		return this.#getAttribute(name);
	}

	close() {
		this.gl.deleteProgram(this.program);
	}
}
