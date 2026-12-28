import { z } from "zod";

const vector = z.tuple([z.number(), z.number(), z.number()]);
const box = z.object({ min: vector, max: vector });
const layer = z.object({ track: z.string().min(1), maxPoints: z.int().positive() });
const tile = box.extend({ id: z.string(), lods: z.object({ coarse: layer, fine: layer }) });

export const manifestSchema = z
	.object({
		version: z.literal(1),
		bounds: box,
		targetHz: z.number().positive(),
		tiles: z.array(tile).nonempty(),
	})
	.refine(({ bounds, tiles }) => {
		const names = new Set(["manifest"]);
		const ids = new Set<string>();
		for (const { id, lods } of tiles) {
			if (ids.has(id)) return false;
			ids.add(id);
			for (const { track } of Object.values(lods)) {
				if (names.has(track)) return false;
				names.add(track);
			}
		}
		return [bounds, ...tiles].every(({ min, max }) => min.every((x, i) => x < max[i]));
	});

export type Manifest = z.infer<typeof manifestSchema>;
export type Box = z.infer<typeof box>;
export type Tile = Manifest["tiles"][number];
export type Lod = keyof Tile["lods"];

export const HEADER = 16;
export const STRIDE = 10;

export interface Frame {
	timestamp: bigint;
	count: number;
	/** Interleaved normalized u16 XYZ and u8 RGB + intensity, ready for WebGL. */
	vertices: Uint8Array;
}

/** One whole tile per group. Leave the records packed and dequantize them in the vertex shader. */
export function decode(bytes: Uint8Array, maxPoints: number): Frame | undefined {
	if (bytes.length < HEADER) return;
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	// Version 1, flags and reserved bits zero.
	if (view.getUint32(0, true) !== 1) return;
	const count = view.getUint32(4, true);
	if (count > maxPoints || bytes.length !== HEADER + count * STRIDE) return;
	return { timestamp: view.getBigUint64(8, true), count, vertices: bytes.subarray(HEADER) };
}
