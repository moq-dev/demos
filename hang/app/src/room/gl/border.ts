import type { Broadcast } from "../broadcast";
import borderFragSource from "./border.frag";
import type { Camera } from "./camera";
import type { GLContext } from "./context";
import { TileShader } from "./shader";

// Draws a tile's border.
export class BorderRenderer {
	#tile: TileShader;

	constructor(context: GLContext) {
		this.#tile = new TileShader(context, borderFragSource);
	}

	render(broadcast: Broadcast, camera: Camera, maxZ: number) {
		if (broadcast.opacity <= 0) return;
		const border = broadcast.border;
		// Expand bounds for the black border, behind both video and audio viz.
		// Inset by 2 * border + 2 to cover the rounded corners and overlap 2px under the video's AA edge.
		this.#tile.begin(broadcast, camera, maxZ, {
			expand: border,
			depthOffset: -0.04,
			ringInset: border * 2 + 2,
		});
		this.#tile.drawRing(broadcast);
	}

	close() {
		this.#tile.close();
	}
}
