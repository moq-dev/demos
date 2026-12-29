import { expect, test } from "bun:test";
import * as fc from "fast-check";
import { decodeState, encodeState, MAX_CAMERAS } from "./wire.ts";

// A fixed seed keeps `just ci` repeatable. FUZZ_CASES and FUZZ_SEED widen it. These properties
// hold for this codec alone. `../differential.ts` compares it with the Rust and Python ones.
fc.configureGlobal({ numRuns: Number(process.env.FUZZ_CASES || 256), seed: Number(process.env.FUZZ_SEED || 1) });

type Triple = [number, number, number];
type Quad = [number, number, number, number];

const float = fc.float({ noNaN: true, noDefaultInfinity: true });
const positive = fc.float({ min: 2 ** -149, noNaN: true, noDefaultInfinity: true });
const pos: fc.Arbitrary<Triple> = fc.tuple(float, float, float);
const quat: fc.Arbitrary<Quad> = fc.tuple(float, float, float, float).filter((q) => q.some((v) => v !== 0));
const quatI16: Quad = [0, 0, 0, 0]; // The encoder reads quat.
const flags = fc.constantFrom(0, 1);

const entity = fc.record({
	entityId: fc.integer({ min: 0, max: 0xffffffff }),
	pos,
	quat,
	quatI16: fc.constant(quatI16),
	uniformScale: positive,
	flags,
});
const camera = fc
	.record({
		cameraIndex: fc.nat(MAX_CAMERAS - 1),
		flags: fc.constant(0),
		pos,
		quat,
		quatI16: fc.constant(quatI16),
		fovDeg: fc.float({ min: 1, max: 179, noNaN: true }),
		clip: fc.uniqueArray(positive, { minLength: 2, maxLength: 2 }),
	})
	.map(({ clip, ...camera }) => ({ ...camera, near: Math.min(...clip), far: Math.max(...clip) }));
const frame = fc.record({
	flags,
	manifestRevision: fc.integer({ min: 1, max: 0xffffffff }),
	timestampUs: fc.bigInt({ min: 0n, max: 2n ** 64n - 1n }),
	entities: fc.uniqueArray(entity, { maxLength: 6, selector: (e) => e.entityId }),
	cameras: fc.uniqueArray(camera, { maxLength: 4, selector: (c) => c.cameraIndex }),
});

/** Decode, treating anything but the codec's own Error, such as an out-of-bounds RangeError, as a failure. */
function attempt(bytes: Uint8Array) {
	try {
		return decodeState(bytes);
	} catch (error) {
		expect((error as Error).constructor).toBe(Error);
		return undefined;
	}
}

test("any valid frame round trips", async () => {
	await fc.assert(
		fc.property(frame, (frame) => {
			const { version, keyframe, ...decoded } = decodeState(encodeState(frame));
			expect([version, keyframe]).toEqual([1, frame.flags === 1]);
			const records = [...frame.entities, ...frame.cameras];
			for (const [i, record] of [...decoded.entities, ...decoded.cameras].entries()) {
				const sent = records[i].quat;
				const length = Math.hypot(...sent);
				for (const [axis, value] of record.quat.entries())
					expect(Math.abs(value - sent[axis] / length)).toBeLessThan(1.5 / 32767);
				// The rest is exact.
				record.quat = sent;
				record.quatI16 = quatI16;
			}
			expect(decoded).toEqual(frame);
		}),
	);
});

test("negating a rotation negates its packed components", async () => {
	await fc.assert(
		fc.property(entity, (entity) => {
			const pack = (quat: Quad) =>
				decodeState(
					encodeState({
						flags: 1,
						manifestRevision: 1,
						timestampUs: 0n,
						entities: [{ ...entity, quat }],
						cameras: [],
					}),
				).entities[0].quatI16;
			const negated = pack(entity.quat.map((v) => -v) as Quad);
			// Adding zero turns -0 into 0.
			expect(negated.map((v) => -v + 0)).toEqual(pack(entity.quat).map((v) => v + 0));
		}),
	);
});

test("every prefix and extension of a frame is refused", async () => {
	await fc.assert(
		fc.property(frame, fc.nat(), fc.nat(255), (frame, cut, extra) => {
			const bytes = encodeState(frame);
			expect(attempt(bytes.subarray(0, cut % bytes.length))).toBeUndefined();
			expect(attempt(new Uint8Array([...bytes, extra]))).toBeUndefined();
		}),
	);
});

test("hostile bytes only fail cleanly, and accepted ones encode again", async () => {
	const edits = fc.array(fc.tuple(fc.nat(), fc.nat(255)), { minLength: 1, maxLength: 3 });
	const seen = { accepted: 0, refused: 0 };
	await fc.assert(
		fc.property(frame, edits, fc.uint8Array({ maxLength: 64 }), (frame, edits, noise) => {
			attempt(noise);
			const bytes = encodeState(frame);
			for (const [at, value] of edits) bytes[at % bytes.length] = value;
			const decoded = attempt(bytes);
			decoded ? seen.accepted++ : seen.refused++;
			if (decoded) {
				const again = encodeState(decoded);
				expect(again.length).toBe(bytes.length);
				expect(again.subarray(0, 20)).toEqual(bytes.subarray(0, 20));
			}
		}),
	);
	expect(Math.min(seen.accepted, seen.refused)).toBeGreaterThan(10);
});
