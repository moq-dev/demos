import backgroundFragSource from "./background.frag";
import backgroundVertSource from "./background.vert";
import type { GLContext } from "./context";
import { Shader } from "./shader";

// Draws the animated background behind the tiles.
export class BackgroundRenderer {
	#glContext: GLContext;
	#program: Shader;
	#vao: WebGLVertexArrayObject;
	#positionBuffer: WebGLBuffer;

	#u_resolution: WebGLUniformLocation;
	#u_time: WebGLUniformLocation;
	#a_position: number;
	#lastWidth = -1;
	#lastHeight = -1;

	constructor(glContext: GLContext) {
		this.#glContext = glContext;
		const gl = glContext.gl;

		this.#program = new Shader(gl, backgroundVertSource, backgroundFragSource);

		let vao: WebGLVertexArrayObject | null = null;
		let positionBuffer: WebGLBuffer | null = null;
		try {
			this.#u_resolution = this.#program.uniform("u_resolution");
			this.#u_time = this.#program.uniform("u_time");
			this.#a_position = this.#program.createAttribute("a_position");

			vao = gl.createVertexArray();
			if (!vao) throw new Error("Failed to create VAO");
			this.#vao = vao;

			positionBuffer = gl.createBuffer();
			if (!positionBuffer) throw new Error("Failed to create position buffer");
			this.#positionBuffer = positionBuffer;

			this.#setupQuad();
		} catch (error) {
			if (positionBuffer) gl.deleteBuffer(positionBuffer);
			if (vao) gl.deleteVertexArray(vao);
			this.#program.close();
			throw error;
		}
	}

	#setupQuad() {
		const gl = this.#glContext.gl;

		// Fullscreen quad vertices (clip space)
		const positions = new Float32Array([-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);

		this.#glContext.bindVertexArray(this.#vao);
		gl.bindBuffer(gl.ARRAY_BUFFER, this.#positionBuffer);
		gl.bufferData(gl.ARRAY_BUFFER, positions, gl.STATIC_DRAW);

		gl.enableVertexAttribArray(this.#a_position);
		gl.vertexAttribPointer(this.#a_position, 2, gl.FLOAT, false, 0, 0);

		this.#glContext.bindVertexArray(null);
	}

	render(now: DOMHighResTimeStamp) {
		const gl = this.#glContext.gl;
		const viewport = this.#glContext.viewport.peek();

		this.#glContext.useProgram(this.#program.program);
		if (viewport.x !== this.#lastWidth || viewport.y !== this.#lastHeight) {
			gl.uniform2f(this.#u_resolution, viewport.x, viewport.y);
			this.#lastWidth = viewport.x;
			this.#lastHeight = viewport.y;
		}
		gl.uniform1f(this.#u_time, now);

		this.#glContext.bindVertexArray(this.#vao);
		gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
	}

	close() {
		const gl = this.#glContext.gl;
		this.#glContext.bindVertexArray(null);
		gl.deleteVertexArray(this.#vao);
		gl.deleteBuffer(this.#positionBuffer);
		this.#program.close();
	}
}
