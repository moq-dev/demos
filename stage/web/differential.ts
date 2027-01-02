/**
 * Prove the three Stage v1 codecs agree: the same generated frames must encode to the same bytes,
 * and the same bytes must decode to the same poses or be rejected by all of them. Only rotations
 * have slack, one step of their packed components, because each language may round them differently.
 *
 * `just stage-differential` builds the Rust peer and runs this. FUZZ_CASES sets the cases per
 * group, and FUZZ_SEED replays or explores another corpus.
 */
import { deepStrictEqual } from "node:assert/strict";
import * as fc from "fast-check";
import { decodeState, encodeState, MAX_CAMERAS, MAX_ENTITIES, type Manifest, type StateFrame } from "./src/wire.ts";

/** Position, quaternion, then scale. Every float is its binary32 bit pattern. */
type Entity = [id: number, flags: number, bits: number[]];
/** Position, quaternion, then vertical FOV, near and far. */
type Camera = [index: number, flags: number, bits: number[]];
type Frame = { revision: number; timestamp: string; keyframe: boolean; entities: Entity[]; cameras: Camera[] };
type Case =
	| { op: "encode"; frame: Frame }
	| { op: "decode"; hex: string; entities: number[]; cameras: number }
	| { op: "delta"; frames: Frame[] };

const root = `${import.meta.dir}/../..`;
const numRuns = Number(process.env.FUZZ_CASES || 256);
const seed = Number(process.env.FUZZ_SEED || 1);
const HEADER = 20;
const ENTITY = 32;
const CAMERA = 36;
const KEYFRAME_INTERVAL_US = 1_000_000n - 33_333n;

const scratch = new DataView(new ArrayBuffer(4));
const bitsOf = (value: number) => {
	scratch.setFloat32(0, value);
	return scratch.getUint32(0);
};
const floatOf = (bits: number) => {
	scratch.setUint32(0, bits);
	return scratch.getFloat32(0);
};

// --- This side of the comparison ---

type Quad = [number, number, number, number];

function parse(frame: Frame): Parameters<typeof encodeState>[0] {
	const split = (bits: number[]) => {
		const [x, y, z, qx, qy, qz, qw, ...rest] = bits.map(floatOf);
		const quat: Quad = [qx, qy, qz, qw];
		return { pos: [x, y, z] as [number, number, number], quat, quatI16: [0, 0, 0, 0] as Quad, rest };
	};
	return {
		flags: Number(frame.keyframe),
		manifestRevision: frame.revision,
		timestampUs: BigInt(frame.timestamp),
		entities: frame.entities.map(([entityId, flags, bits]) => {
			const { rest, ...pose } = split(bits);
			return { entityId, flags, ...pose, uniformScale: rest[0] };
		}),
		cameras: frame.cameras.map(([cameraIndex, flags, bits]) => {
			const { rest, ...pose } = split(bits);
			return { cameraIndex, flags, ...pose, fovDeg: rest[0], near: rest[1], far: rest[2] };
		}),
	};
}

function render(frame: StateFrame): Frame {
	return {
		revision: frame.manifestRevision,
		timestamp: String(frame.timestampUs),
		keyframe: frame.keyframe,
		entities: frame.entities.map((e) => [e.entityId, e.flags, [...e.pos, ...e.quat, e.uniformScale].map(bitsOf)]),
		cameras: frame.cameras.map((c) => [
			c.cameraIndex,
			c.flags,
			[...c.pos, ...c.quat, c.fovDeg, c.near, c.far].map(bitsOf),
		]),
	};
}

/** The codec rejects with a plain Error. A RangeError or TypeError is a bug, not a rejection. */
function attempt<T>(run: () => T): T | null {
	try {
		return run();
	} catch (error) {
		if ((error as Error).constructor !== Error) throw error;
		return null;
	}
}

const encode = (frame: Frame) => attempt(() => Buffer.from(encodeState(parse(frame))).toString("hex"));
const decode = (hex: string, entities: number[], cameras: number) =>
	attempt(() => {
		// decodeState reads nothing else from a manifest.
		const manifest = { entities: entities.map((id) => ({ id })), cameras: Array(cameras).fill({}) };
		return render(decodeState(new Uint8Array(Buffer.from(hex, "hex")), manifest as unknown as Manifest));
	});

// --- Generators ---

const float = fc.float({ noNaN: true, noDefaultInfinity: true });
const MIN = 2 ** -149;
const MAX = (2 - 2 ** -23) * 2 ** 127;
const coordinate = fc.oneof(float, fc.constantFrom(0, -0, 1, -1, MIN, -MIN, MAX, -MAX));
const position = fc.tuple(coordinate, coordinate, coordinate);

const unit = fc.float({ min: -1, max: 1, noNaN: true });
/** Components within a few binary32 steps of a rounding boundary at (step + 0.5) / 32767. */
const boundary = fc
	.tuple(fc.integer({ min: -32767, max: 32766 }), fc.constantFrom(-1e-7, 0, 1e-7), fc.nat(3))
	.map(([step, nudge, axis]) => {
		const value = Math.fround((step + 0.5) / 32767 + nudge);
		const quat: Quad = [0, 0, 0, 0];
		quat[axis] = value;
		quat[(axis + 1) % 4] = Math.fround(Math.sqrt(Math.max(0, 1 - value * value)));
		return quat;
	});
/** Lengths near the ends of the binary32 range. */
const extreme = fc.constantFrom<Quad[]>(
	[1, 1, 1, 1],
	[MIN, 0, 0, 0],
	[MIN, -MIN, MIN, MIN],
	[1e-30, 0, 0, 1e-30].map(Math.fround) as Quad,
	[MAX, MAX, MAX, -MAX],
	[-0, 0, -0, -1],
);
const quaternion = fc
	.oneof(
		{ weight: 3, arbitrary: fc.tuple(unit, unit, unit, unit) },
		{ weight: 3, arbitrary: boundary },
		{ weight: 1, arbitrary: fc.tuple(float, float, float, float) },
		{ weight: 1, arbitrary: extreme },
	)
	.map((quat): Quad => (quat.some((v) => v !== 0) ? quat : [0, 0, 0, 1]))
	.chain((quat) => fc.boolean().map((flip) => (flip ? (quat.map((v) => -v) as Quad) : quat)));

const positive = fc.oneof(
	fc.float({ min: Math.fround(0.001), max: 1000, noNaN: true }),
	fc.float({ min: MIN, noNaN: true, noDefaultInfinity: true }),
	fc.constantFrom(MIN, 1, MAX),
);
const fov = fc.oneof(
	fc.float({ min: 1, max: 179, noNaN: true }),
	fc.constantFrom(MIN, 60, Math.fround(179.99998474121094)),
);
const clip = fc
	.uniqueArray(positive, { minLength: 2, maxLength: 2 })
	.map((range) => range.sort((a, b) => a - b) as [number, number]);
const flag = fc.constantFrom(0, 1);
const u32 = fc.oneof(
	fc.integer({ min: 0, max: 0xffffffff }),
	fc.constantFrom(0, 1, 0x7fffffff, 0x80000000, 0xffffffff),
);

const entity = (id: fc.Arbitrary<number>) =>
	fc
		.tuple(id, flag, position, quaternion, positive)
		.map(([id, flags, pos, quat, scale]): Entity => [id, flags, [...pos, ...quat, scale].map(bitsOf)]);
const camera = fc
	.tuple(fc.integer({ min: 0, max: MAX_CAMERAS - 1 }), position, quaternion, fov, clip)
	.map(([index, pos, quat, fov, clip]): Camera => [index, 0, [...pos, ...quat, fov, ...clip].map(bitsOf)]);

const frame: fc.Arbitrary<Frame> = fc
	.record({
		revision: fc.oneof(fc.integer({ min: 1, max: 0xffffffff }), fc.constantFrom(1, 0xffffffff)),
		timestamp: fc
			.oneof(fc.bigInt({ min: 0n, max: 2n ** 64n - 1n }), fc.constantFrom(0n, 2n ** 53n + 1n, 2n ** 64n - 1n))
			.map(String),
		keyframe: fc.boolean(),
		entities: fc.uniqueArray(entity(u32), { maxLength: 6, selector: ([id]) => id }),
		cameras: fc.uniqueArray(camera, { maxLength: 4, selector: ([index]) => index }),
		director: fc.nat(5),
	})
	.map(({ director, ...frame }) => {
		if (frame.cameras[director]) frame.cameras[director][1] = 1;
		return frame;
	});

/** One hostile edit of an otherwise valid frame, for the encoders. */
const hostileFrame = fc
	.tuple(frame, entity(u32), camera, fc.nat(9), fc.nat(), fc.constantFrom(NaN, Infinity, -Infinity, 0, -1, -0))
	.map(([frame, spare, view, edit, at, value]): Frame => {
		const next = structuredClone(frame);
		if (edit === 0) next.revision = 0;
		// A duplicate ID, two directors, and camera indices no manifest can hold.
		else if (edit === 1) next.entities.push(spare, structuredClone(spare));
		else if (edit === 2) next.cameras.push(view, structuredClone(view));
		else if (edit === 3) next.cameras = [0, 1].map((index) => [index, 1, view[2]]);
		else if (edit === 4) next.cameras = [[MAX_CAMERAS + (at % (0x10000 - MAX_CAMERAS)), 0, view[2]]];
		else if (edit === 5) next.entities = [[1, 1, spare[2].map((bits, i) => (i >= 3 && i < 7 ? 0 : bits))]];
		else {
			// Any float may be hostile. The codecs must agree even where the value is legal, such as pos = 0.
			const records: (Entity | Camera)[] = edit % 2 ? [spare] : [view];
			records[0][2][at % records[0][2].length] = bitsOf(value);
			if (edit % 2) next.entities = [spare];
			else next.cameras = [view];
		}
		return next;
	});

const special = fc.constantFrom(0, 1, 2, 0x8000, 0xffff, 0x7f800000, 0xff800000, 0x7fc00000, 0x80000000, 0xffffffff);
type Edit = { kind: number; at: number; bit: number; value: number };
const edit: fc.Arbitrary<Edit> = fc.record({
	kind: fc.nat(7),
	at: fc.nat(),
	bit: fc.nat(7),
	value: fc.oneof(special, u32),
});

/** Mutate wire bytes: field-aligned where possible, so edits reach the record checks. */
function mutate(source: Uint8Array<ArrayBuffer>, { kind, at, bit, value }: Edit): Uint8Array<ArrayBuffer> {
	if (kind === 0) return source.slice(0, at % (source.length + 1));
	if (kind === 1) return new Uint8Array([...source, ...new Uint8Array(1 + (at % 40)).fill(value)]);
	const bytes = source.slice();
	if (bytes.length < HEADER) return bytes;
	const view = new DataView(bytes.buffer);
	const entities = view.getUint16(16, true);
	const cameras = view.getUint16(18, true);
	const complete = bytes.length === HEADER + ENTITY * entities + CAMERA * cameras;
	if (kind === 2) bytes[at % bytes.length] ^= 1 << bit;
	else if (kind === 3) view.setUint16(16 + (at % 2) * 2, value & 0xffff, true);
	else if (kind === 4) view.setUint32((at % (bytes.length >> 2)) * 4, value, true);
	else if (kind === 5) view.setUint16((at % (bytes.length >> 1)) * 2, value & 0xffff, true);
	else if (kind === 6 && complete && entities > 1)
		bytes.copyWithin(HEADER, HEADER + ENTITY, HEADER + ENTITY + 4); // A duplicate ID.
	else if (kind === 7 && complete && entities) {
		const quat = HEADER + ENTITY * (at % entities) + 16;
		bytes.fill(0, quat, quat + 8);
	}
	return bytes;
}

const nudge = fc.oneof(
	fc.constantFrom(0, 0.0001, 0.0004, 0.000499, 0.0005, 0.000501, 0.001, -0.0004, -0.000501),
	fc.float({ min: Math.fround(-0.001), max: Math.fround(0.001), noNaN: true }),
);
// Keep clear of the exact angle, where binary64 acos itself has no agreed last bit.
const turn = fc.constantFrom(0, 0.01, 0.03, 0.0499, 0.0501, 0.06, -0.0499, -0.0501, 90);
const faultKind = fc.oneof(
	{ weight: 5, arbitrary: fc.constant(undefined) },
	{
		weight: 1,
		arbitrary: fc.constantFrom(
			"dup-entity",
			"dup-camera",
			"bad-clip",
			"two-directors",
			"zero-revision",
			"bad-camera-index",
			"bad-fov",
			"nan-pos",
			"zero-quat",
		),
	},
);
const step = fc.record({
	key: fc.nat(9).map((n) => n === 0),
	dt: fc.constantFrom(0, 33_333, 33_333, 33_333, 250_000, 966_666, 966_667, 999_990, 1_000_000),
	bumpRevision: fc.nat(9).map((n) => n === 0),
	fault: faultKind,
	moves: fc.array(
		fc.record({
			keep: fc.nat(5).map((n) => n > 0),
			move: fc.tuple(nudge, nudge, nudge),
			axis: fc.nat(5),
			turn,
			flip: fc.boolean(),
			flags: fc.nat(9).map((n) => n === 0),
			extra: fc.nat(9).map((n) => n === 0),
		}),
		{ minLength: 6, maxLength: 6 },
	),
});

function corruptFrame(base: Frame, fault: string): Frame {
	const bad = structuredClone(base);
	const defaultEntity = (): Entity => [0, 1, [0, 0, 0, 0, 0, 0, 1, 1].map(bitsOf)];
	const defaultCamera = (index: number, flags = 0): Camera => [
		index,
		flags,
		[0, 0, 0, 0, 0, 0, 1, 60, 0.1, 10].map(bitsOf),
	];
	if (fault === "dup-entity") {
		const copy = structuredClone(bad.entities[0] ?? defaultEntity());
		bad.entities.push(copy, ...(bad.entities.length ? [] : [structuredClone(copy)]));
	} else if (fault === "dup-camera") {
		const copy = structuredClone(bad.cameras[0] ?? defaultCamera(0));
		bad.cameras.push(copy, ...(bad.cameras.length ? [] : [structuredClone(copy)]));
	} else if (fault === "bad-clip") {
		const cam = bad.cameras[0] ?? defaultCamera(0);
		cam[2][9] = cam[2][8];
		if (!bad.cameras.length) bad.cameras.push(cam);
	} else if (fault === "two-directors") {
		if (bad.cameras.length < 2) {
			const used = new Set(bad.cameras.map(([idx]) => idx));
			for (let idx = 0; bad.cameras.length < 2; idx++) if (!used.has(idx)) bad.cameras.push(defaultCamera(idx, 1));
		}
		bad.cameras[0][1] = 1;
		bad.cameras[1][1] = 1;
	} else if (fault === "zero-revision") {
		bad.revision = 0;
	} else if (fault === "bad-camera-index") {
		bad.cameras.push(defaultCamera(MAX_CAMERAS));
	} else if (fault === "bad-fov") {
		const cam = bad.cameras[0] ?? defaultCamera(0);
		cam[2][7] = bitsOf(180);
		if (!bad.cameras.length) bad.cameras.push(cam);
	} else if (fault === "nan-pos") {
		const ent = bad.entities[0] ?? defaultEntity();
		ent[2][0] = bitsOf(NaN);
		if (!bad.entities.length) bad.entities.push(ent);
	} else if (fault === "zero-quat") {
		const ent = bad.entities[0] ?? defaultEntity();
		ent[2].splice(3, 4, 0, 0, 0, 0);
		if (!bad.entities.length) bad.entities.push(ent);
	}
	return bad;
}

/** A session covering non-keyframe starts, revision changes, >= 1 s intervals, and mid-session faults. */
const session = fc
	.record({
		startKey: fc.boolean(),
		first: fc.uniqueArray(entity(fc.nat(9)), { maxLength: 3, selector: ([id]) => id }),
		cameras: fc.uniqueArray(camera, { maxLength: 3, selector: ([index]) => index }),
		steps: fc.array(step, { minLength: 2, maxLength: 12 }),
	})
	.map(({ startKey, first, cameras, steps }): Frame[] => {
		// Large enough for submillimetre motion, small enough for binary32 to resolve it.
		const settle = (bits: number[]) =>
			bits.map((b, i) => (i < 3 ? bitsOf(Math.fround(0.00025 * (i + 1))) : i < 7 ? bitsOf(i === 6 ? 1 : 0) : b));
		let actors: (Entity | Camera)[] = [
			...first.map(([id, flags, bits]): Entity => [id, flags, settle(bits)]),
			...cameras.map(([index, flags, bits]): Camera => [index, flags, settle(bits)]),
		];
		const angles = actors.map(() => 0);
		let revision = 1;
		let timestamp = 0n;
		const frames: Frame[] = [];
		const all = [{ key: startKey, dt: 0, bumpRevision: false, fault: undefined, moves: [] }, ...steps];
		for (const { key, dt, bumpRevision, fault, moves } of all) {
			const nextRevision = bumpRevision ? revision + 1 : revision;
			const nextTimestamp = timestamp + BigInt(dt);
			let director = false;
			const nextAngles = [...angles];
			const nextActors = actors.map(([id, flags, bits], i): Entity | Camera => {
				const change = moves[i];
				if (!change) return [id, flags, bits];
				const next = [...bits];
				const isCamera = i >= first.length;
				for (let axis = 0; axis < 3; axis++)
					if (change.axis === axis || change.axis > 3) next[axis] = bitsOf(floatOf(bits[axis]) + change.move[axis]);
				nextAngles[i] += (change.turn * Math.PI) / 360;
				const sign = change.flip ? -1 : 1;
				next.splice(3, 4, ...[0, Math.sin(nextAngles[i]) * sign, 0, Math.cos(nextAngles[i]) * sign].map(bitsOf));
				if (change.extra) next[7] = bitsOf(isCamera ? 90 : 2);
				let active = change.flags ? 1 - flags : flags;
				if (isCamera) {
					if (director) active = 0;
					director ||= active === 1;
				}
				return [id, active, next];
			});
			const sent = nextActors.filter((_, i) => moves[i]?.keep ?? true);
			const candidate: Frame = {
				revision: nextRevision,
				timestamp: String(nextTimestamp),
				keyframe: key,
				entities: sent.filter((a): a is Entity => nextActors.indexOf(a) < first.length),
				cameras: sent.filter((a): a is Camera => nextActors.indexOf(a) >= first.length),
			};
			if (fault) {
				// Emit a rejected frame with mutated poses/metadata, then keep actors at pre-fault state
				// so the next valid frame exposes any baseline corruption.
				frames.push(corruptFrame(candidate, fault));
				continue;
			}
			actors = nextActors;
			for (let i = 0; i < angles.length; i++) angles[i] = nextAngles[i];
			revision = nextRevision;
			timestamp = nextTimestamp;
			frames.push(candidate);
		}
		return frames;
	});

/** Explicit boundary sessions for non-keyframe starts, 30 Hz keyframe intervals, revision bumps, and rejected frames. */
const deltaBoundaries: Frame[][] = (() => {
	const ent = (id: number, x: number, flags = 1): Entity => [id, flags, [x, 0, 0, 0, 0, 0, 1, 1].map(bitsOf)];
	const cam = (index: number, flags: number, x = 0, near = 0.1, far = 10): Camera => [
		index,
		flags,
		[x, 0, 0, 0, 0, 0, 1, 60, near, far].map(bitsOf),
	];
	return [
		// Non-keyframe start, exact 966_666 us (delta) vs 966_667 us (keyframe), 30 Hz frame 30 (999_990 us), and revision bump.
		[
			{ revision: 1, timestamp: "0", keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1)] },
			{ revision: 1, timestamp: "966666", keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1)] },
			{ revision: 1, timestamp: "966667", keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1)] },
			{ revision: 1, timestamp: String(966667 + 999990), keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1)] },
			{
				revision: 2,
				timestamp: String(966667 + 999990 + 33333),
				keyframe: false,
				entities: [ent(1, 0)],
				cameras: [cam(0, 1)],
			},
		],
		// Rejected frames mid-session must never corrupt baseline, revision, or keyframe timer:
		// unchanged duplicate entity, moved entity + bad camera clip, bad keyframe, and unchanged+new second director.
		[
			{ revision: 1, timestamp: "0", keyframe: true, entities: [ent(1, 0)], cameras: [cam(0, 1), cam(1, 0)] },
			{ revision: 1, timestamp: "33333", keyframe: false, entities: [ent(1, 0), ent(1, 0)], cameras: [cam(0, 1)] },
			{ revision: 1, timestamp: "66666", keyframe: false, entities: [ent(1, 1)], cameras: [cam(0, 1, 0, 1, 1)] },
			{ revision: 2, timestamp: "1000000", keyframe: true, entities: [ent(1, 2)], cameras: [cam(0, 1, 0, 1, 1)] },
			{ revision: 1, timestamp: "99999", keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1), cam(1, 1)] },
			// Same pose as tick 0 should still be omitted as a delta; moved pose should be emitted.
			{ revision: 1, timestamp: "133332", keyframe: false, entities: [ent(1, 0)], cameras: [cam(0, 1), cam(1, 0)] },
			{ revision: 1, timestamp: "166665", keyframe: false, entities: [ent(1, 1)], cameras: [cam(0, 1), cam(1, 0)] },
		],
	];
})();

/** One step that ends as near 0.5 mm as binary32 allows, across zero where subtracting in binary32 rounds. */
const threshold = fc
	.tuple(fc.float({ min: 0, max: Math.fround(0.0005), noNaN: true }), fc.nat(2), fc.constantFrom(1, -1))
	.map(([from, axis, sign]): Frame[] =>
		[from, from - 0.0005].map((value, tick) => {
			const pos = [0, 0, 0];
			pos[axis] = value * sign;
			return {
				revision: 1,
				timestamp: String(tick),
				keyframe: tick === 0,
				entities: [[1, 1, [...pos, 0, 0, 0, 1, 1].map(bitsOf)]],
				cameras: [[0, 1, [...pos, 0, 0, 0, 1, 60, 1, 2].map(bitsOf)]],
			};
		}),
	);

// --- The comparison ---

function peer(name: string, command: string[], cases: Case[]): unknown[] {
	const { exitCode, stdout } = Bun.spawnSync(command, {
		cwd: root,
		stdin: Buffer.from(cases.map((c) => `${JSON.stringify(c)}\n`).join("")),
		stderr: "inherit",
		maxBuffer: Number.POSITIVE_INFINITY,
	});
	const results = stdout.toString().split("\n").slice(0, -1);
	if (exitCode !== 0 || results.length !== cases.length) {
		const culprit = JSON.stringify(cases[results.length]);
		throw new Error(`${name} exited ${exitCode} after ${results.length} of ${cases.length} cases, near ${culprit}`);
	}
	return results.map((line) => JSON.parse(line));
}

const sample = <T>(arbitrary: fc.Arbitrary<T>, offset: number) =>
	fc.sample(arbitrary, { numRuns, seed: seed + offset });

const valid = await sample(frame, 0);
const limits = (entities: number, cameras: number): Frame => ({
	...valid[0],
	entities: Array.from({ length: entities }, (_, id) => [id, 1, [0, 0, 0, 0, 0, 0, 1, 1].map(bitsOf)]),
	cameras: Array.from({ length: cameras }, (_, index) => [index, 0, [0, 0, 0, 0, 0, 0, 1, 60, 1, 2].map(bitsOf)]),
});
valid.push(limits(0, 0), limits(MAX_ENTITIES, MAX_CAMERAS));
const hostile = [...(await sample(hostileFrame, 1)), limits(MAX_ENTITIES + 1, 0), limits(0, MAX_CAMERAS + 1)];

const edits = fc.array(fc.array(edit, { minLength: 1, maxLength: 3 }), { minLength: 4, maxLength: 4 });
const mutations = await sample(edits, 3);
const decodes = valid.flatMap((frame, i): Case[] => {
	const hex = encode(frame);
	if (hex === null) throw new Error(`TypeScript rejected a valid frame: ${JSON.stringify(frame)}`);
	const known = frame.entities.map(([id]) => id);
	const cases: Case[] = [{ op: "decode", hex, entities: known, cameras: MAX_CAMERAS }];
	// An unknown ID or index, then byte edits.
	if (known.length) cases.push({ op: "decode", hex, entities: known.slice(1), cameras: MAX_CAMERAS });
	if (frame.cameras.length) cases.push({ op: "decode", hex, entities: known, cameras: frame.cameras[0][0] });
	for (const edits of mutations[i % mutations.length]) {
		const bytes = edits.reduce(mutate, new Uint8Array(Buffer.from(hex, "hex")));
		cases.push({ op: "decode", hex: Buffer.from(bytes).toString("hex"), entities: known, cameras: MAX_CAMERAS });
	}
	return cases;
});

const cases: Case[] = [
	...[...valid, ...hostile].map((frame): Case => ({ op: "encode", frame })),
	...decodes,
	...[...deltaBoundaries, ...(await sample(session, 2)), ...(await sample(threshold, 4))].map(
		(frames): Case => ({ op: "delta", frames }),
	),
];

const peers = {
	Rust: peer("Rust", [process.env.STAGE_WIRE_PEER ?? "target/debug/examples/stage_wire_peer"], cases),
	Python: peer("Python", ["python3", "stage/mujoco/tests/wire_peer.py"], cases),
};

/** Replace every rotation component close enough to the expected one, leaving all else to compare exactly. */
function snap(actual: unknown, expected: unknown): unknown {
	if (Array.isArray(actual) && Array.isArray(expected)) return actual.map((item, i) => snap(item, expected[i]));
	if (typeof actual === "string" && typeof expected === "string") return snapBytes(actual, expected);
	const [ours, theirs] = [actual, expected] as (Frame | null)[];
	if (!ours?.entities || !theirs?.entities) return actual;
	const records = <T extends Entity | Camera>(mine: T[], other: T[]) =>
		mine.map(([id, flags, bits], i) => {
			// These come from the same packed bytes, so only binary32 rounding may differ.
			const near = (b: number, at: number) =>
				at >= 3 && at < 7 && Math.abs(floatOf(b) - floatOf(other[i]?.[2][at])) <= 2 ** -22;
			return [id, flags, bits.map((b, at) => (near(b, at) ? other[i][2][at] : b))];
		});
	return {
		...ours,
		entities: records(ours.entities, theirs.entities),
		cameras: records(ours.cameras, theirs.cameras),
	};
}

function snapBytes(actual: string, expected: string): string {
	if (actual.length !== expected.length) return actual;
	const [ours, theirs] = [Buffer.from(actual, "hex"), Buffer.from(expected, "hex")];
	const entities = HEADER + ENTITY * theirs.readUInt16LE(16);
	for (let record = HEADER; record < theirs.length; record += record < entities ? ENTITY : CAMERA) {
		for (let at = record + 16; at < record + 24; at += 2)
			if (Math.abs(ours.readInt16LE(at) - theirs.readInt16LE(at)) <= 1) theirs.copy(ours, at, at, at + 2);
	}
	return ours.toString("hex");
}

const tally = { accepted: 0, rejected: 0, deltas: 0, omitted: 0, deltaRejected: 0 };
let failures = 0;
for (const [i, item] of cases.entries()) {
	const check = (name: string, actual: unknown, expected: unknown) => {
		try {
			deepStrictEqual(snap(actual, expected), expected);
		} catch {
			// One root cause usually fails many cases. A few of them are enough to read.
			if (failures++ < 5)
				console.error(
					`${name} disagrees on case ${i} (seed ${seed})\n  case ${JSON.stringify(item)}\n  ` +
						`${name} ${JSON.stringify(actual)}\n  expected ${JSON.stringify(expected)}`,
				);
		}
	};
	if (item.op === "delta") {
		// Only producers filter, so compare them with each other and have the viewer read the result.
		check("Python", peers.Python[i], peers.Rust[i]);
		let lastRevision: number | undefined;
		let lastKeyframeUs: bigint | undefined;
		for (const [tick, hex] of (peers.Rust[i] as (string | null)[]).entries()) {
			const input = item.frames[tick];
			const validInput = encode(input) !== null;
			check("Rust validity", hex !== null, validInput);
			if (hex === null) {
				tally.deltaRejected++;
				continue;
			}
			const { keyframe, revision, timestamp, entities, cameras } = input;
			const sent = decode(
				hex,
				entities.map(([id]) => id),
				MAX_CAMERAS,
			);
			const ts = BigInt(timestamp);
			const expectedKeyframe =
				keyframe ||
				lastRevision !== revision ||
				lastKeyframeUs === undefined ||
				ts - lastKeyframeUs >= KEYFRAME_INTERVAL_US;
			check("Rust keyframe", sent?.keyframe, expectedKeyframe);
			if (expectedKeyframe) {
				lastRevision = revision;
				lastKeyframeUs = ts;
			}
			tally.deltas++;
			tally.omitted += entities.length + cameras.length - (sent?.entities.length ?? 0) - (sent?.cameras.length ?? 0);
		}
		continue;
	}
	const expected = item.op === "encode" ? encode(item.frame) : decode(item.hex, item.entities, item.cameras);
	expected === null ? tally.rejected++ : tally.accepted++;
	check("Rust", peers.Rust[i], expected);
	check("Python", peers.Python[i], expected);
}
console.log(`stage differential: ${cases.length} cases, ${JSON.stringify(tally)}`);
if (failures) throw new Error(`${failures} disagreements between the Stage codecs`);
// Guard against a generator that stops exercising one side.
if (Object.values(tally).some((count) => count < numRuns / 2)) throw new Error("the corpus is lopsided");
