import { expect, test } from "bun:test";
import { decode } from "./wire.ts";

// A pointcloud/README.md frame in a non-aligned transport slice, including both endpoints.
const bytes = Uint8Array.of(
	99,
	1,
	0,
	0,
	0,
	2,
	0,
	0,
	0,
	8,
	7,
	6,
	5,
	4,
	3,
	2,
	1,
	0,
	0,
	255,
	255,
	52,
	18,
	1,
	2,
	3,
	255,
	255,
	255,
	0,
	0,
	0,
	0,
	200,
	100,
	0,
	70,
	99,
).subarray(1, -1);

test("v1 reads little-endian u64 time and exposes the original interleaved GPU records", () => {
	const frame = decode(bytes, 2);
	expect(frame?.timestamp).toBe(0x0102030405060708n);
	expect(frame?.count).toBe(2);
	expect(frame?.vertices.buffer).toBe(bytes.buffer);
	expect(frame?.vertices).toEqual(bytes.subarray(16));
	expect(frame?.vertices.byteOffset).toBe(17);
	expect(frame?.vertices[9]).toBe(255);
	expect(frame?.vertices[19]).toBe(70);
});

test("malformed headers, wrong lengths and over-budget frames are dropped", () => {
	for (const offset of [0, 1, 2, 3, 4, 7]) {
		const corrupt = bytes.slice();
		corrupt[offset] += 1;
		expect(decode(corrupt, 4)).toBeUndefined();
	}
	expect(decode(bytes.subarray(0, 15), 2)).toBeUndefined();
	expect(decode(bytes.subarray(0, -1), 2)).toBeUndefined();
	expect(decode(new Uint8Array([...bytes, 0]), 2)).toBeUndefined();
	expect(decode(bytes, 1)).toBeUndefined();
	expect(decode(Uint8Array.of(1, ...new Array(15).fill(0)), 1)?.count).toBe(0);
});
