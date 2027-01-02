import type { Broadcast } from "../broadcast";
import borderFragSource from "./border.frag";
import type { Camera } from "./camera";
import type { GLContext } from "./context";
import { TileShader } from "./shader";

// Draws a tile's border.
export class BorderRenderer {
	#tile: TileShader;
	#u_filled: WebGLUniformLocation;

	constructor(context: GLContext) {
		this.#tile = new TileShader(context, borderFragSource);
		try {
			this.#u_filled = this.#tile.program.uniform("u_filled");
		} catch (error) {
			this.#tile.close();
			throw error;
		}
	}

	render(broadcast: Broadcast, camera: Camera, maxZ: number, modifiers?: { filled?: boolean }) {
		if (broadcast.opacity <= 0) return;
		const border = broadcast.border;
		const filled = !!modifiers?.filled || broadcast.deform.active;
		// Expand bounds for the black border, behind both video and audio viz.
		// Inset by 2 * border + 2 to cover the rounded corners and overlap 2px under the video's AA edge.
		this.#tile.begin(broadcast, camera, maxZ, {
			expand: border,
			depthOffset: -0.04,
			ringInset: filled ? undefined : border * 2 + 2,
		});
		this.#tile.program.gl.uniform1i(this.#u_filled, filled ? 1 : 0);
		if (filled) this.#tile.draw(broadcast);
		else this.#tile.drawRing(broadcast);
	}

	close() {
		this.#tile.close();
	}
}
