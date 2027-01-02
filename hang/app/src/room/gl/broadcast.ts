import type { Broadcast } from "../broadcast";
import broadcastFragSource from "./broadcast.frag";
import type { Camera } from "./camera";
import type { GLContext } from "./context";
import { TileShader } from "./shader";

// Draws a tile's video or avatar.
export class BroadcastRenderer {
	#context: GLContext;
	#tile: TileShader;
	#u_frameOpacity: WebGLUniformLocation;
	#u_avatarActive: WebGLUniformLocation;
	#u_flip: WebGLUniformLocation;

	constructor(context: GLContext) {
		this.#context = context;
		this.#tile = new TileShader(context, broadcastFragSource);
		try {
			this.#u_frameOpacity = this.#tile.program.uniform("u_frameOpacity");
			const frameTexture = this.#tile.program.uniform("u_frameTexture");
			const avatarTexture = this.#tile.program.uniform("u_avatarTexture");
			this.#u_avatarActive = this.#tile.program.uniform("u_avatarActive");
			this.#u_flip = this.#tile.program.uniform("u_flip");

			// Bind constant sampler units once per program.
			const gl = context.gl;
			context.useProgram(this.#tile.program.program);
			gl.uniform1i(frameTexture, 0);
			gl.uniform1i(avatarTexture, 1);
		} catch (error) {
			this.#tile.close();
			throw error;
		}
	}

	render(broadcast: Broadcast, camera: Camera, maxZ: number, modifiers?: { dragging?: boolean }) {
		if (broadcast.opacity <= 0) return;
		const textures = broadcast.video.textures.peek();
		if (!textures) return;

		this.#tile.begin(broadcast, camera, maxZ, {
			opacity: modifiers?.dragging ? broadcast.opacity * 0.7 : broadcast.opacity,
		});

		const gl = this.#context.gl;
		gl.uniform1f(this.#u_frameOpacity, broadcast.video.frameOpacity);
		gl.uniform1i(this.#u_flip, broadcast.source.video.flip.peek() ? 1 : 0);

		gl.activeTexture(gl.TEXTURE0);
		gl.bindTexture(gl.TEXTURE_2D, textures.frame);

		gl.activeTexture(gl.TEXTURE1);
		gl.bindTexture(gl.TEXTURE_2D, textures.avatar);
		gl.uniform1i(this.#u_avatarActive, broadcast.video.avatarSize.peek() ? 1 : 0);

		this.#tile.draw(broadcast);
	}

	close() {
		this.#tile.close();
	}
}
