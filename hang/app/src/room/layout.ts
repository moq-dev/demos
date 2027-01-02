import * as Clock from "@moq/clock";
import { Bounds, Vector } from "./geometry";

export type Layout = "spatial" | "grid" | "speaker";

export function layout(value: string | null): Layout {
	return value === "grid" || value === "speaker" ? value : "spatial";
}

/** A fitted picture in canvas coordinates. Only thumbnails have an SD ceiling on high-density displays. */
export interface Slot {
	bounds: Bounds;
	strip: boolean;
}

export function pixels(slot: Slot, ratio: number): number {
	const area = slot.bounds.area() * ratio ** 2;
	return slot.strip ? Math.min(area, 640 * 360) : area;
}

// Leave room for the volume ring. In a crowded strip, shrink the gutter along with the picture.
function fit(center: Vector, cell: Vector, aspect: number): Bounds {
	if (!Number.isFinite(aspect) || aspect <= 0) aspect = 1;
	const gap = Math.min(24, cell.x / 5, cell.y / 5);
	const height = Math.min(cell.y - gap, (cell.x - gap) / aspect);
	const size = new Vector(height * aspect, height);
	return new Bounds(center.sub(size.div(2)), size);
}

/** Pick the grid that shows the most picture, then center the partial last row. */
export function grid(area: Bounds, aspects: number[]): Slot[] {
	if (!aspects.length) return [];
	let columns = 1;
	let best = 0;
	for (let count = 1; count <= aspects.length; count++) {
		const cell = new Vector(area.size.x / count, area.size.y / Math.ceil(aspects.length / count));
		let score = 0;
		for (const aspect of aspects) score += fit(area.position, cell, aspect).area();
		if (score > best) {
			best = score;
			columns = count;
		}
	}

	const cell = new Vector(area.size.x / columns, area.size.y / Math.ceil(aspects.length / columns));
	return aspects.map((aspect, index) => {
		const row = Math.floor(index / columns);
		const count = Math.min(columns, aspects.length - row * columns);
		const x = area.size.x / 2 + ((index % columns) - (count - 1) / 2) * cell.x;
		const center = area.position.add(new Vector(x, (row + 0.5) * cell.y));
		return { bounds: fit(center, cell, aspect), strip: false };
	});
}

/** Put the strip below or beside the stage, whichever leaves more of the shared picture visible. */
export function stage(area: Bounds, aspects: number[], focus: number): Slot[] {
	const count = aspects.length - 1;
	if (count <= 0) return grid(area, aspects);
	const { x: width, y: height } = area.size;
	const bottom = Math.min(152, height / 4, (width / count) * 0.75);
	const right = Math.min(240, width / 4, (height / count) * 1.6);
	const main = (size: Vector) => fit(area.position.add(size.div(2)), size, aspects[focus]);
	const above = main(new Vector(width, height - bottom));
	const left = main(new Vector(width - right, height));
	const side = left.area() > above.area();
	const cell = side
		? new Vector(right, Math.min(height / count, right * 0.75))
		: new Vector(Math.min(width / count, bottom * 1.65), bottom);

	return aspects.map((aspect, index) => {
		if (index === focus) return { bounds: side ? left : above, strip: false };
		const offset = (index < focus ? index : index - 1) - (count - 1) / 2;
		const center = side
			? new Vector(width - right / 2, height / 2 + offset * cell.y)
			: new Vector(width / 2 + offset * cell.x, height - bottom / 2);
		return { bounds: fit(area.position.add(center), cell, aspect), strip: true };
	});
}

/** Ignore short noises and keep the last speaker through quiet gaps. */
export class Speaker<T> {
	#candidate?: T;
	#since = Clock.now();

	update(loudest: T | undefined): T | undefined {
		if (loudest !== this.#candidate) {
			this.#candidate = loudest;
			this.#since = Clock.now();
		}
		if (loudest && Clock.now().since(this.#since).asMillis() >= 350) return loudest;
	}

	/** Drop a departing candidate so it is neither promoted nor retained. */
	forget(value: T): void {
		if (this.#candidate === value) this.#candidate = undefined;
	}
}
