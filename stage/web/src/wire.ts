import { Path } from "@moq/net";
import { z } from "zod";

export const MAX_ASSETS = 256;
export const MAX_ENTITIES = 4096;
export const MAX_CAMERAS = 64;
export const MAX_COARSE_BYTES = 4 * 1024 * 1024;
export const MAX_FINE_BYTES = 24 * 1024 * 1024;

const finite = z.number().finite();
const nonnegative = finite.nonnegative();
const positive = finite.positive();
const u32 = z.number().int().nonnegative().max(0xffffffff);
const vec3 = z.tuple([finite, finite, finite]);
const color = vec3.refine(
	(value) => value.every((component) => component >= 0 && component <= 1),
	"color out of range",
);
const box = z
	.object({ min: vec3, max: vec3 })
	.strict()
	.superRefine((value, ctx) => {
		for (let index = 0; index < 3; index++) {
			if (value.min[index] > value.max[index]) {
				ctx.addIssue({ code: "custom", message: "bounds are not ordered" });
				break;
			}
		}
	});

function unitQuaternion(quat: readonly number[]): boolean {
	return quat.length === 4 && quat.every(Number.isFinite) && Math.hypot(...quat) > 0;
}

function normalizedQuat(values: readonly number[]): [number, number, number, number] {
	if (!unitQuaternion(values)) throw new Error("quat must be finite and non-zero");
	// Math.hypot rounds differently per engine. Encoders must agree to the last bit.
	const [x, y, z, w] = values;
	const length = Math.sqrt(x * x + y * y + z * z + w * w);
	if (length === 0 || !Number.isFinite(length)) {
		const scale = 2 ** (length === 0 ? 768 : -768);
		return normalizedQuat(values.map((v) => v * scale));
	}
	return [x / length, y / length, z / length, w / length];
}

const transform = z
	.object({ pos: vec3, quat: z.tuple([finite, finite, finite, finite]), uniformScale: positive })
	.strict()
	.superRefine((value, ctx) => {
		// Accept roundoff from producers that normalize in single precision.
		if (Math.abs(Math.hypot(...value.quat) - 1) > 4 * 2 ** -23)
			ctx.addIssue({ code: "custom", message: "expected unit quaternion" });
		else value.quat = normalizedQuat(value.quat);
	});

const name = z.string().min(1);
const path = name.refine((value) => {
	try {
		Path.from(value);
		return true;
	} catch {
		return false;
	}
}, "invalid MoQ path");
const segment = path.refine((value) => !value.includes("/"), "must be one path segment");

function assetRef(maxBytes: number) {
	return z
		.object({
			track: name,
			sha256: z.string().regex(/^[0-9a-f]{64}$/),
			bytes: z.number().int().positive().max(maxBytes),
		})
		.strict()
		.refine((value) => value.track === `assets/${value.sha256}`, "asset track must match digest");
}

const asset = z
	.object({
		kind: z.enum(["glb", "spz"]),
		lods: z.object({ coarse: assetRef(MAX_COARSE_BYTES).optional(), fine: assetRef(MAX_FINE_BYTES) }).strict(),
	})
	.strict();

const controllable = z
	.object({ agentId: segment, kind: z.enum(["ik_target", "drive"]), bounds: box.optional() })
	.strict();
const entity = z
	.object({
		id: u32,
		name: z.string(),
		parentId: u32.optional(),
		assetId: name.optional(),
		kind: z.enum(["static", "dynamic", "robot", "screen"]),
		proxyBox: box.optional(),
		initialTransform: transform,
		controllable: controllable.optional(),
	})
	.strict();
const camera = z
	.object({
		id: name,
		label: z.string(),
		entityId: u32.optional(),
		localOffset: transform.optional(),
		fovDeg: finite,
		near: positive,
		far: positive,
	})
	.strict()
	.superRefine((value, ctx) => {
		if (!(value.fovDeg > 0 && value.fovDeg < 180))
			ctx.addIssue({ code: "custom", message: "camera fov is out of range" });
		if (!(value.near < value.far)) ctx.addIssue({ code: "custom", message: "camera clip range is invalid" });
	});
const videoTexture = z
	.object({
		id: name,
		targetEntityId: u32,
		meshName: name.optional(),
		broadcast: path.refine((value) => value.endsWith(".hang"), "video broadcast must end in .hang"),
		rendition: name.optional(),
		aspect: positive.optional(),
		frustumCameraId: name.optional(),
	})
	.strict();

export const manifestSchema = z
	.object({
		version: z.literal(1),
		revision: u32.refine((value) => value > 0, "revision must be positive"),
		bounds: box,
		targetHz: positive,
		cameraPolicy: z.object({ defaultCamera: name, allowFreeCam: z.boolean(), freeCamBounds: box.optional() }).strict(),
		assets: z.record(name, asset),
		environment: z
			.object({
				splatAssetId: name.optional(),
				transform: transform.optional(),
				skyColor: color.optional(),
				ambientIntensity: nonnegative.optional(),
				directionalLight: z
					.object({ direction: vec3, color, intensity: nonnegative })
					.strict()
					.refine((value) => Math.hypot(...value.direction) > 0, "direction must be non-zero")
					.optional(),
			})
			.strict(),
		entities: z.array(entity).max(MAX_ENTITIES),
		cameras: z.array(camera).min(1).max(MAX_CAMERAS),
		videoTextures: z.array(videoTexture),
	})
	.strict()
	.superRefine((value, ctx) => {
		const fail = (message: string) => ctx.addIssue({ code: "custom", message });
		if (Object.keys(value.assets).length > MAX_ASSETS) fail("too many assets");

		const entities = new Map(value.entities.map((item) => [item.id, item]));
		const cameras = new Set(value.cameras.map((item) => item.id));
		const videos = new Set<string>();
		if (entities.size !== value.entities.length) fail("duplicate entity id");
		if (cameras.size !== value.cameras.length) fail("duplicate camera id");
		for (const video of value.videoTextures) {
			if (videos.has(video.id)) fail("duplicate video id");
			videos.add(video.id);
		}
		if (!cameras.has(value.cameraPolicy.defaultCamera)) fail("default camera is unknown");
		if (value.environment.splatAssetId !== undefined && value.assets[value.environment.splatAssetId]?.kind !== "spz")
			fail("environment splatAssetId must reference an spz asset");

		const digestMetadata = new Map<string, string>();
		for (const assetValue of Object.values(value.assets)) {
			for (const ref of Object.values(assetValue.lods)) {
				if (!ref) continue;
				const metadata = `${assetValue.kind}:${ref.bytes}`;
				const previous = digestMetadata.get(ref.sha256);
				if (previous !== undefined && previous !== metadata) fail("conflicting metadata for one asset digest");
				digestMetadata.set(ref.sha256, metadata);
			}
		}

		const agents = new Map<string, string>();
		const visited = new Set<number>();
		for (const item of value.entities) {
			if (item.assetId !== undefined && value.assets[item.assetId]?.kind !== "glb") fail("entity asset must be GLB");
			if (item.controllable) {
				const workspace = JSON.stringify([item.controllable.kind, item.controllable.bounds]);
				const previous = agents.get(item.controllable.agentId);
				if (previous !== undefined && previous !== workspace) fail("inconsistent agent workspace or command");
				agents.set(item.controllable.agentId, workspace);
			}
			const chain = new Set<number>();
			let id: number | undefined = item.id;
			while (id !== undefined && !visited.has(id)) {
				if (chain.has(id)) {
					fail("entity parent cycle");
					break;
				}
				chain.add(id);
				const parent = entities.get(id);
				if (!parent) {
					fail("unknown entity parent");
					break;
				}
				id = parent.parentId;
			}
			for (const ancestor of chain) visited.add(ancestor);
		}
		for (const item of value.cameras)
			if (item.entityId !== undefined && !entities.has(item.entityId)) fail("unknown camera entity");
		for (const item of value.videoTextures) {
			if (!entities.has(item.targetEntityId)) fail("unknown video entity");
			if (item.frustumCameraId !== undefined && !cameras.has(item.frustumCameraId)) fail("unknown frustum camera");
		}
	});

const echo = {
	sequence: z.number().int().positive().safe(),
	timestamps: z.tuple([z.object({ label: z.literal("sent"), ts: z.int().nonnegative() }).strict()]),
};
const statusFlags = { estopped: z.boolean().optional(), workspaceClamped: z.boolean().optional() };
export const statusSchema = z
	.object({
		tickHz: nonnegative,
		demand: z.boolean(),
		parked: z.boolean(),
		equivalentVideoKbps: nonnegative,
		agents: z.record(
			segment,
			z.discriminatedUnion("mode", [
				z.object({ mode: z.literal("autonomous"), ...statusFlags }).strict(),
				z.object({ mode: z.literal("piloted"), pilotId: segment, ...echo, ...statusFlags }).strict(),
			]),
		),
	})
	.strict();

export const controlSchema = z.discriminatedUnion("type", [
	z
		.object({
			type: z.literal("ik_target"),
			...echo,
			x: finite,
			y: finite,
			z: finite,
			gripper: finite.transform((v) => Math.max(0, Math.min(1, v))),
		})
		.strict(),
	z.object({ type: z.literal("drive"), ...echo, linear: finite, angular: finite }).strict(),
	...(["estop", "reset_estop", "respawn"] as const).map((type) =>
		z.object({ type: z.literal(type), ...echo }).strict(),
	),
]);

export type Manifest = z.infer<typeof manifestSchema>;
export type Status = z.infer<typeof statusSchema>;
export type Control = z.infer<typeof controlSchema>;
export type Transform = Manifest["entities"][number]["initialTransform"];
export type Box = Manifest["bounds"];
export type AssetRef = Manifest["assets"][string]["lods"]["fine"];
export type Entity = Manifest["entities"][number];
export type Camera = Manifest["cameras"][number];

export interface StateEntity {
	entityId: number;
	pos: [number, number, number];
	quatI16: [number, number, number, number];
	quat: [number, number, number, number];
	uniformScale: number;
	flags: number;
}

export interface StateCamera {
	cameraIndex: number;
	flags: number;
	pos: [number, number, number];
	quatI16: [number, number, number, number];
	quat: [number, number, number, number];
	fovDeg: number;
	near: number;
	far: number;
}

export interface StateFrame {
	version: 1;
	flags: number;
	keyframe: boolean;
	manifestRevision: number;
	timestampUs: bigint;
	entities: StateEntity[];
	cameras: StateCamera[];
}

function finiteValue(value: number, field: string): number {
	if (!Number.isFinite(value)) throw new Error(`invalid ${field}`);
	return value;
}

function decodeQuat(
	view: DataView,
	offset: number,
): { quatI16: [number, number, number, number]; quat: [number, number, number, number] } {
	const quatI16 = [
		view.getInt16(offset, true),
		view.getInt16(offset + 2, true),
		view.getInt16(offset + 4, true),
		view.getInt16(offset + 6, true),
	] as [number, number, number, number];
	if (quatI16.some((value) => value === -32768) || Math.hypot(...quatI16) === 0) throw new Error("invalid quaternion");
	const quat = normalizedQuat(quatI16);
	return { quatI16, quat };
}

/** Check the fixed header and record lengths without walking or allocating the records. */
export function decodeStateHeader(input: ArrayBuffer | Uint8Array) {
	const bytes = input instanceof ArrayBuffer ? new Uint8Array(input) : input;
	if (bytes.byteLength < 20) throw new Error("truncated");
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	if (view.getUint8(0) !== 1) throw new Error("bad version");
	const flags = view.getUint8(1);
	if ((flags & ~1) !== 0) throw new Error("invalid flags");
	if (view.getUint16(2, true) !== 0) throw new Error("invalid reserved bits");
	const manifestRevision = view.getUint32(4, true);
	if (manifestRevision === 0) throw new Error("invalid revision");
	const timestampUs = view.getBigUint64(8, true);
	const entityCount = view.getUint16(16, true);
	const cameraCount = view.getUint16(18, true);
	if (entityCount > MAX_ENTITIES) throw new Error("entity count overflow");
	if (cameraCount > MAX_CAMERAS) throw new Error("camera count overflow");
	const expected = 20 + entityCount * 32 + cameraCount * 36;
	if (bytes.byteLength < expected) throw new Error("truncated record");
	if (bytes.byteLength > expected) throw new Error("trailing bytes");

	return { view, flags, keyframe: (flags & 1) !== 0, manifestRevision, timestampUs, entityCount, cameraCount };
}

/** Decode one complete Stage v1 state frame, rejecting malformed lengths and records. */
export function decodeState(input: ArrayBuffer | Uint8Array, manifest?: Manifest): StateFrame {
	const { view, flags, keyframe, manifestRevision, timestampUs, entityCount, cameraCount } = decodeStateHeader(input);
	const entities: StateEntity[] = [];
	const known = manifest && new Set(manifest.entities.map((e) => e.id));
	const entityIds = new Set<number>();
	let offset = 20;
	for (let index = 0; index < entityCount; index++) {
		const entityId = view.getUint32(offset, true);
		if (known && !known.has(entityId)) throw new Error("unknown entity");
		if (entityIds.has(entityId)) throw new Error("duplicate entity id");
		entityIds.add(entityId);
		const pos = [
			view.getFloat32(offset + 4, true),
			view.getFloat32(offset + 8, true),
			view.getFloat32(offset + 12, true),
		] as [number, number, number];
		for (const value of pos) finiteValue(value, "position");
		const quat = decodeQuat(view, offset + 16);
		const uniformScale = finiteValue(view.getFloat32(offset + 24, true), "scale");
		if (uniformScale <= 0) throw new Error("invalid scale");
		const flags = view.getUint32(offset + 28, true);
		if ((flags & ~1) !== 0) throw new Error("invalid entity flags");
		entities.push({ entityId, pos, ...quat, uniformScale, flags });
		offset += 32;
	}

	const cameras: StateCamera[] = [];
	const cameraIndices = new Set<number>();
	for (let index = 0; index < cameraCount; index++) {
		const cameraIndex = view.getUint16(offset, true);
		if (cameraIndex >= (manifest?.cameras.length ?? MAX_CAMERAS) || cameraIndices.has(cameraIndex))
			throw new Error("duplicate or invalid camera index");
		cameraIndices.add(cameraIndex);
		const flags = view.getUint16(offset + 2, true);
		if ((flags & ~1) !== 0) throw new Error("invalid camera flags");
		const pos = [
			view.getFloat32(offset + 4, true),
			view.getFloat32(offset + 8, true),
			view.getFloat32(offset + 12, true),
		] as [number, number, number];
		for (const value of pos) finiteValue(value, "camera position");
		const quat = decodeQuat(view, offset + 16);
		const fovDeg = finiteValue(view.getFloat32(offset + 24, true), "camera fov");
		const near = finiteValue(view.getFloat32(offset + 28, true), "camera near");
		const far = finiteValue(view.getFloat32(offset + 32, true), "camera far");
		if (!(fovDeg > 0 && fovDeg < 180 && near > 0 && near < far)) throw new Error("invalid camera projection");
		cameras.push({ cameraIndex, flags, pos, ...quat, fovDeg, near, far });
		offset += 36;
	}
	if (cameras.filter((camera) => camera.flags !== 0).length > 1) throw new Error("multiple directors");
	return { version: 1, flags, keyframe, manifestRevision, timestampUs, entities, cameras };
}

/** Encode a state frame using normalized signed int16 quaternions. */
export function encodeState(
	frame: Omit<StateFrame, "version" | "keyframe"> & Partial<Pick<StateFrame, "version">>,
): Uint8Array {
	const flags = frame.flags ?? 0;
	if (frame.version !== undefined && frame.version !== 1) throw new Error("invalid version");
	if (
		![0, 1].includes(flags) ||
		!Number.isInteger(frame.manifestRevision) ||
		frame.manifestRevision <= 0 ||
		frame.manifestRevision > 0xffffffff
	)
		throw new Error("invalid state header");
	if (frame.timestampUs < 0n || frame.timestampUs > 0xffffffffffffffffn) throw new Error("invalid timestamp");
	if (frame.entities.length > MAX_ENTITIES || frame.cameras.length > MAX_CAMERAS)
		throw new Error("state count overflow");
	const bytes = new Uint8Array(20 + frame.entities.length * 32 + frame.cameras.length * 36);
	const view = new DataView(bytes.buffer);
	view.setUint8(0, 1);
	view.setUint8(1, flags);
	view.setUint32(4, frame.manifestRevision, true);
	view.setBigUint64(8, frame.timestampUs, true);
	view.setUint16(16, frame.entities.length, true);
	view.setUint16(18, frame.cameras.length, true);
	let offset = 20;
	const writeQuat = (quat: readonly number[], at: number) => {
		const normalized = normalizedQuat(quat);
		for (let index = 0; index < 4; index++)
			view.setInt16(
				at + index * 2,
				Math.sign(normalized[index]) * Math.round(Math.abs(normalized[index]) * 32767),
				true,
			);
	};
	for (const entity of frame.entities) {
		if (
			!Number.isInteger(entity.entityId) ||
			entity.entityId < 0 ||
			entity.entityId > 0xffffffff ||
			![0, 1].includes(entity.flags)
		)
			throw new Error("invalid entity");
		view.setUint32(offset, entity.entityId, true);
		for (const [index, value] of entity.pos.entries())
			view.setFloat32(offset + 4 + index * 4, finiteValue(value, "position"), true);
		writeQuat(entity.quat, offset + 16);
		const scale = finiteValue(entity.uniformScale, "scale");
		if (scale <= 0) throw new Error("invalid scale");
		view.setFloat32(offset + 24, scale, true);
		view.setUint32(offset + 28, entity.flags, true);
		offset += 32;
	}
	for (const camera of frame.cameras) {
		if (
			!Number.isInteger(camera.cameraIndex) ||
			camera.cameraIndex < 0 ||
			camera.cameraIndex >= MAX_CAMERAS ||
			![0, 1].includes(camera.flags)
		)
			throw new Error("invalid camera");
		view.setUint16(offset, camera.cameraIndex, true);
		view.setUint16(offset + 2, camera.flags, true);
		for (const [index, value] of camera.pos.entries())
			view.setFloat32(offset + 4 + index * 4, finiteValue(value, "camera position"), true);
		writeQuat(camera.quat, offset + 16);
		view.setFloat32(offset + 24, finiteValue(camera.fovDeg, "camera fov"), true);
		view.setFloat32(offset + 28, finiteValue(camera.near, "camera near"), true);
		view.setFloat32(offset + 32, finiteValue(camera.far, "camera far"), true);
		offset += 36;
	}
	decodeState(bytes);
	return bytes;
}
