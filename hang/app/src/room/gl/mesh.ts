import type { GLContext } from "./context";

/** A static geometry over the unit square, uploaded once and shared by every tile. */
export class Mesh {
	readonly vertices: WebGLBuffer;
	readonly indices: WebGLBuffer;
	readonly count: number;
	#gl: WebGL2RenderingContext;

	/** Upload a grid of `cells` by `cells` squares; a single cell is a plain quad. */
	constructor(gl: WebGL2RenderingContext, cells: number);
	constructor(gl: WebGL2RenderingContext, vertices: Float32Array, indices: Uint16Array);
	constructor(gl: WebGL2RenderingContext, cellsOrVertices: number | Float32Array, customIndices?: Uint16Array) {
		this.#gl = gl;

		let vertices: Float32Array;
		let indices: Uint16Array;
		if (typeof cellsOrVertices === "number") {
			const cells = cellsOrVertices;
			const row = cells + 1;
			vertices = new Float32Array(row * row * 2);
			for (let y = 0; y <= cells; y++) {
				for (let x = 0; x <= cells; x++) {
					const i = (y * row + x) * 2;
					vertices[i] = x / cells;
					vertices[i + 1] = y / cells;
				}
			}

			indices = new Uint16Array(cells * cells * 6);
			let i = 0;
			for (let y = 0; y < cells; y++) {
				for (let x = 0; x < cells; x++) {
					const topLeft = y * row + x;
					const topRight = topLeft + 1;
					const bottomLeft = topLeft + row;
					const bottomRight = bottomLeft + 1;
					indices.set([topLeft, topRight, bottomRight, topLeft, bottomRight, bottomLeft], i);
					i += 6;
				}
			}
		} else {
			vertices = cellsOrVertices;
			indices = customIndices ?? new Uint16Array(0);
		}
		this.count = indices.length;

		this.vertices = gl.createBuffer();
		gl.bindBuffer(gl.ARRAY_BUFFER, this.vertices);
		gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
		gl.bindBuffer(gl.ARRAY_BUFFER, null);

		this.indices = gl.createBuffer();
		gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.indices);
		gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
		gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, null);
	}

	/**
	 * Upload an 8-triangle hollow rectangular frame whose outer vertices lie at [0, 1] and inner vertices
	 * are tagged at [2, 3] so the vertex shader insets them by `u_inset` without rasterizing the tile interior.
	 */
	static ring(gl: WebGL2RenderingContext): Mesh {
		const vertices = new Float32Array([
			// Outer corners: TL, TR, BR, BL
			0, 0, 1, 0, 1, 1, 0, 1,
			// Inner corners (offset by +2 so tile.vert insets them): TL, TR, BR, BL
			2, 2, 3, 2, 3, 3, 2, 3,
		]);
		const indices = new Uint16Array([
			0,
			1,
			5,
			0,
			5,
			4, // top
			1,
			2,
			6,
			1,
			6,
			5, // right
			2,
			3,
			7,
			2,
			7,
			6, // bottom
			3,
			0,
			4,
			3,
			4,
			7, // left
		]);
		return new Mesh(gl, vertices, indices);
	}

	close() {
		this.#gl.deleteBuffer(this.vertices);
		this.#gl.deleteBuffer(this.indices);
	}
}

/** One program's vertex arrays for the shared quad, grid, and hollow ring. */
export class Meshes {
	#context: GLContext;
	#quad: WebGLVertexArrayObject;
	#grid: WebGLVertexArrayObject;
	#ring: WebGLVertexArrayObject;

	/** Bind all shared meshes to the program's `a_position` attribute at `position`. */
	constructor(context: GLContext, position: number) {
		this.#context = context;
		this.#quad = this.#bind(context.quad, position);
		this.#grid = this.#bind(context.grid, position);
		this.#ring = this.#bind(context.ring, position);
	}

	#bind(mesh: Mesh, position: number): WebGLVertexArrayObject {
		const gl = this.#context.gl;
		const vao = gl.createVertexArray();
		this.#context.bindVertexArray(vao);
		gl.bindBuffer(gl.ARRAY_BUFFER, mesh.vertices);
		gl.enableVertexAttribArray(position);
		gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
		gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, mesh.indices);
		this.#context.bindVertexArray(null);
		return vao;
	}

	/** Draw the grid while the tile wobbles, so it bends smoothly, and the plain quad otherwise. */
	draw(deformed: boolean) {
		const gl = this.#context.gl;
		const mesh = deformed ? this.#context.grid : this.#context.quad;
		this.#context.bindVertexArray(deformed ? this.#grid : this.#quad);
		gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_SHORT, 0);
	}

	/** Draw the grid while the tile wobbles and the hollow ring otherwise, skipping interior pixels. */
	drawRing(deformed: boolean) {
		const gl = this.#context.gl;
		const mesh = deformed ? this.#context.grid : this.#context.ring;
		this.#context.bindVertexArray(deformed ? this.#grid : this.#ring);
		gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_SHORT, 0);
	}

	close() {
		const gl = this.#context.gl;
		this.#context.bindVertexArray(null);
		gl.deleteVertexArray(this.#quad);
		gl.deleteVertexArray(this.#grid);
		gl.deleteVertexArray(this.#ring);
	}
}
