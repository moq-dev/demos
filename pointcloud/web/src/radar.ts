import { type Camera, FOV } from "./camera.ts";
import type { Tiles } from "./tiles.ts";

/** X/Z map of actual subscriptions, with the horizontal extent of the camera's central rays. */
export function radar(svg: SVGSVGElement, tiles: Tiles) {
	const {
		tiles: grid,
		bounds: { min, max },
	} = tiles.manifest;
	svg.setAttribute("viewBox", [min[0], min[2], max[0] - min[0], max[2] - min[2]].join(" "));
	const cells = grid.map(({ min, max }) => {
		const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
		rect.setAttribute("x", String(min[0]));
		rect.setAttribute("y", String(min[2]));
		rect.setAttribute("width", String(max[0] - min[0]));
		rect.setAttribute("height", String(max[2] - min[2]));
		return rect;
	});
	svg.querySelector("g")?.replaceChildren(...cells);
	const path = svg.querySelector("path");
	const eye = svg.querySelector("circle");
	return (camera: Camera, aspect: number) => {
		for (const [i, tile] of grid.entries()) cells[i].setAttribute("class", tiles.active.get(tile)?.lod ?? "");
		const [x, , z] = camera.eye;
		const half = Math.atan((aspect * Math.tan(FOV / 2)) / Math.cos(camera.pitch));
		const ray = (angle: number) => [x - camera.span * 5 * Math.sin(angle), z - camera.span * 5 * Math.cos(angle)];
		path?.setAttribute("d", `M${ray(camera.yaw - half)} L${x},${z} L${ray(camera.yaw + half)}`);
		eye?.setAttribute("cx", String(x));
		eye?.setAttribute("cy", String(z));
		eye?.setAttribute("r", String(camera.span * 0.04));
	};
}
