import { create } from "@moq/demo-ui/dom";

export function svg<K extends keyof SVGElementTagNameMap>(tag: K, attributes: Record<string, string | number>) {
	const element = document.createElementNS("http://www.w3.org/2000/svg", tag);
	for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, String(value));
	return element;
}

// Vehicles face up (-Z) at zero yaw. Only these local paths enter the SVG.
const paths = {
	car: "M6 9V5Q6 2 9 2H15Q18 2 18 5V9ZM6 12H18V22H6ZM4 6V8M20 6V8M4 17V20M20 17V20",
	robot: "M5 6Q12 1 19 6V18L16 21H8L5 18ZM9 9H15M10 15H14M2 10V16M22 10V16",
	drone:
		"M8 8L16 16M8 16L16 8M9 5a4 4 0 1 1-8 0a4 4 0 1 1 8 0M23 5a4 4 0 1 1-8 0a4 4 0 1 1 8 0M9 19a4 4 0 1 1-8 0a4 4 0 1 1 8 0M23 19a4 4 0 1 1-8 0a4 4 0 1 1 8 0M12 4V12",
	Respawn: "M3 4V10H9M3 10A9 9 0 1 1 5 18",
	Release: "M10 3H4V21H10M9 12H22L17 7M22 12L17 17",
	pilot: "M16 7a4 4 0 1 1-8 0a4 4 0 1 1 8 0M4 21a8 7 0 0 1 16 0Z",
	signal: "M4 20V17M9 20V13M14 20V9M19 20V4",
	gamepad: "M7 6H17Q21 6 22 17Q22 21 17 17L15 15H9L7 17Q2 21 2 17Q3 6 7 6ZM6 11H10M8 9V13M15 12H15.2M18 10H18.2",
	altitude: "M4 21H20M12 17V3L6 9M12 3L18 9",
	map: "M2 5L9 2L15 5L22 2V19L15 22L9 19L2 22ZM9 2V19M15 5V22",
	close: "M5 5L19 19M19 5L5 19",
	previous: "M15 5L8 12L15 19",
	next: "M9 5L16 12L9 19",
};
/** Decorative, unless `label` gives it words that the visible text beside it leaves out. */
export function icon(name: keyof typeof paths, label?: string) {
	const attributes: Record<string, string> = label ? { role: "img", "aria-label": label } : { "aria-hidden": "true" };
	const host = create("span", { className: "icon", dataset: { icon: name }, attributes });
	const image = svg("svg", {
		viewBox: "0 0 24 24",
		fill: "none",
		stroke: "currentColor",
		"stroke-width": 2,
		"stroke-linecap": "round",
		"stroke-linejoin": "round",
	});
	image.append(svg("path", { d: paths[name] }));
	host.append(image);
	return host;
}
