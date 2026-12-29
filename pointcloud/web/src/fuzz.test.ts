import { expect, test } from "bun:test";
import * as fc from "fast-check";
import fixtures from "../../fixtures/tiles.json";
import { decode, HEADER, STRIDE } from "./wire.ts";

// A fixed seed keeps `just ci` repeatable. FUZZ_CASES and FUZZ_SEED widen it.
fc.configureGlobal({ numRuns: Number(process.env.FUZZ_CASES || 256), seed: Number(process.env.FUZZ_SEED || 1) });

/** Place `bytes` inside a larger transport buffer, whose neighbours no read may reach. */
function slice(bytes: Uint8Array, offset = 3) {
	const buffer = new Uint8Array(bytes.length + offset + 5).fill(0xff);
	buffer.set(bytes, offset);
	return buffer.subarray(offset, offset + bytes.length);
}
const fromHex = (hex: string) => slice(new Uint8Array(Buffer.from(hex, "hex")));

for (const { name, maxPoints, timestampUs, points, hex } of fixtures.valid) {
	test(`decodes golden ${name}`, () => {
		const frame = decode(fromHex(hex), maxPoints);
		if (!frame) throw new Error("rejected");
		expect(frame.timestamp).toBe(BigInt(timestampUs));
		expect(frame.count).toBe(points.length);
		expect(frame.vertices.length).toBe(points.length * STRIDE);
		const view = new DataView(frame.vertices.buffer, frame.vertices.byteOffset, frame.vertices.byteLength);
		for (const [i, { quantized, rgb, intensity }] of points.entries()) {
			const at = i * STRIDE;
			expect([0, 2, 4].map((axis) => view.getUint16(at + axis, true))).toEqual(quantized);
			expect([...frame.vertices.subarray(at + 6, at + STRIDE)]).toEqual([...rgb, intensity]);
		}
	});
}

for (const { reason, maxPoints, hex } of fixtures.hostile) {
	test(`drops hostile frame: ${reason}`, () => expect(decode(fromHex(hex), maxPoints)).toBeUndefined());
}

/** The README's layout, read a byte at a time. */
function accepts(bytes: Uint8Array, maxPoints: number) {
	if (bytes.length < 16 || bytes[0] !== 1 || bytes[1] || bytes[2] || bytes[3]) return false;
	const count = bytes[4] + bytes[5] * 2 ** 8 + bytes[6] * 2 ** 16 + bytes[7] * 2 ** 24;
	return count <= maxPoints && bytes.length === 16 + count * 10;
}

const records = fc.nat(12).chain((count) => fc.uint8Array({ minLength: count * STRIDE, maxLength: count * STRIDE }));
const u64 = fc.bigInt({ min: 0n, max: 2n ** 64n - 1n });

test("any header and records are exposed exactly, without copying", async () => {
	await fc.assert(
		fc.property(records, u64, fc.nat(9), (records, timestamp, offset) => {
			const count = records.length / STRIDE;
			const header = new DataView(new ArrayBuffer(HEADER));
			header.setUint8(0, 1);
			header.setUint32(4, count, true);
			header.setBigUint64(8, timestamp, true);
			const bytes = slice(new Uint8Array([...new Uint8Array(header.buffer), ...records]), offset);
			const frame = decode(bytes, count);
			expect(frame).toEqual({ timestamp, count, vertices: records });
			expect(frame?.vertices.buffer).toBe(bytes.buffer);
			if (count) expect(decode(bytes, count - 1)).toBeUndefined();
		}),
	);
});

test("hostile bytes never throw and only the documented layout is accepted", async () => {
	const golden = fixtures.valid.map(({ hex }) => new Uint8Array(Buffer.from(hex, "hex")));
	const edited = fc
		.tuple(
			fc.constantFrom(...golden),
			fc.array(fc.tuple(fc.nat(), fc.nat(255)), { maxLength: 2 }),
			fc.nat(3),
			fc.uint8Array({ maxLength: 20 }),
		)
		.map(([source, edits, cut, tail]) => {
			const bytes = source.slice();
			// Favour the header, where every byte but the timestamp decides acceptance.
			for (const [at, value] of edits) bytes[at % (at % 3 ? HEADER / 2 : bytes.length)] = value;
			return new Uint8Array([
				...bytes.subarray(0, cut ? bytes.length : (edits[0]?.[0] ?? 0) % bytes.length),
				...(cut > 1 ? [] : tail),
			]);
		});
	const seen = { true: 0, false: 0 };
	await fc.assert(
		fc.property(
			fc.oneof(edited, fc.uint8Array({ maxLength: 64 })),
			fc.constantFrom(0, 2, 4, 0xffffffff),
			(source, max) => {
				const bytes = slice(source);
				const frame = decode(bytes, max);
				expect(frame !== undefined).toBe(accepts(bytes, max));
				seen[`${frame !== undefined}`]++;
				if (frame) expect(frame.vertices).toEqual(bytes.subarray(HEADER));
			},
		),
	);
	expect(Math.min(seen.true, seen.false)).toBeGreaterThan(10);
});
