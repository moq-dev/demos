import { z } from "zod";

export const MAX_ASSETS = 256;
export const MAX_ENTITIES = 4096;
export const MAX_CAMERAS = 64;
export const MAX_COARSE_BYTES = 4 * 1024 * 1024;
export const MAX_FINE_BYTES = 24 * 1024 * 1024;

const finite = z.number().finite();
const vec3 = z.tuple([finite, finite, finite]);
const box = z.object({ min: vec3, max: vec3 }).strict();
const transform = z
	.object({ pos: vec3, quat: z.tuple([finite, finite, finite, finite]), uniformScale: finite })
	.strict()
	.superRefine((value, ctx) => {
		if (value.uniformScale <= 0) ctx.addIssue({ code: "custom", message: "uniformScale must be positive" });
		if (!unitQuaternion(value.quat)) ctx.addIssue({ code: "custom", message: "quat must be finite and non-zero" });
	});

function orderedBox(value: { min: number[]; max: number[] }): boolean {
	return value.min.every((component, index) => component < value.max[index]);
}

const assetRef = z
	.object({ track: z.string().min(1), sha256: z.string().regex(/^[0-9a-f]{64}$/), bytes: z.int().positive() })
	.strict();
const lods = z.object({ coarse: assetRef.optional(), fine: assetRef }).strict();
const asset = z.object({ kind: z.enum(["glb", "spz"]), lods }).strict();
const controllable = z
	.object({ agentId: z.string().min(1), kind: z.enum(["ik_target", "drive"]), bounds: box.optional() })
	.strict();
const camera = z
	.object({
		id: z.string().min(1),
		label: z.string(),
		entityId: z.int().nonnegative().optional(),
		localOffset: transform.optional(),
		fovDeg: finite,
		near: finite,
		far: finite,
	})
	.strict()
	.superRefine((value, ctx) => {
		if (!(value.fovDeg > 0 && value.fovDeg < 180))
			ctx.addIssue({ code: "custom", message: "camera fov is out of range" });
		if (!(value.near > 0 && value.near < value.far))
			ctx.addIssue({ code: "custom", message: "camera clip range is invalid" });
	});

export const manifestSchema = z
	.object({
		version: z.literal(1),
		revision: z.int().nonnegative(),
		bounds: box,
		targetHz: finite,
		cameraPolicy: z
			.object({ defaultCamera: z.string().min(1), allowFreeCam: z.boolean(), freeCamBounds: box.optional() })
			.strict(),
		assets: z.record(z.string().min(1), asset),
		environment: z
			.object({
				splatAssetId: z.string().min(1).optional(),
				transform: transform.optional(),
				skyColor: vec3.optional(),
				ambientIntensity: finite.optional(),
				directionalLight: z.object({ direction: vec3, color: vec3, intensity: finite }).strict().optional(),
			})
			.strict(),
		entities: z.array(
			z
				.object({
					id: z.int().nonnegative(),
					name: z.string(),
					parentId: z.int().nonnegative().optional(),
					assetId: z.string().min(1).optional(),
					kind: z.enum(["static", "dynamic", "robot", "screen"]),
					proxyBox: box.optional(),
					initialTransform: transform,
					controllable: controllable.optional(),
				})
				.strict(),
		),
		cameras: z.array(camera),
		videoTextures: z.array(
			z
				.object({
					id: z.string().min(1),
					targetEntityId: z.int().nonnegative(),
					meshName: z.string().min(1).optional(),
					broadcast: z.string().min(1),
					rendition: z.string().min(1).optional(),
					aspect: finite.optional(),
					frustumCameraId: z.string().min(1).optional(),
				})
				.strict(),
		),
	})
	.strict()
	.superRefine((value, ctx) => {
		if (!(value.targetHz > 0)) ctx.addIssue({ code: "custom", message: "targetHz must be positive" });
		if (!orderedBox(value.bounds)) ctx.addIssue({ code: "custom", message: "bounds are not ordered" });
		if (Object.keys(value.assets).length > MAX_ASSETS) ctx.addIssue({ code: "custom", message: "too many assets" });
		if (value.entities.length > MAX_ENTITIES) ctx.addIssue({ code: "custom", message: "too many entities" });
		if (value.cameras.length < 1 || value.cameras.length > MAX_CAMERAS)
			ctx.addIssue({ code: "custom", message: "camera count is out of range" });
		const entities = new Set<number>();
		for (const item of value.entities) {
			if (entities.has(item.id)) ctx.addIssue({ code: "custom", message: `duplicate entity ${item.id}` });
			entities.add(item.id);
			if (item.parentId !== undefined && !value.entities.some((parent) => parent.id === item.parentId))
				ctx.addIssue({ code: "custom", message: `unknown parent ${item.parentId}` });
			if (item.assetId !== undefined && !Object.hasOwn(value.assets, item.assetId))
				ctx.addIssue({ code: "custom", message: `unknown asset ${item.assetId}` });
		}
		const cameras = new Set<string>();
		for (const item of value.cameras) {
			if (cameras.has(item.id)) ctx.addIssue({ code: "custom", message: `duplicate camera ${item.id}` });
			cameras.add(item.id);
			if (item.entityId !== undefined && !entities.has(item.entityId))
				ctx.addIssue({ code: "custom", message: `unknown camera entity ${item.entityId}` });
		}
		if (!cameras.has(value.cameraPolicy.defaultCamera))
			ctx.addIssue({ code: "custom", message: "default camera is unknown" });
		for (const item of value.videoTextures) {
			if (!entities.has(item.targetEntityId))
				ctx.addIssue({ code: "custom", message: `unknown video entity ${item.targetEntityId}` });
			if (item.frustumCameraId !== undefined && !cameras.has(item.frustumCameraId))
				ctx.addIssue({ code: "custom", message: `unknown frustum camera ${item.frustumCameraId}` });
			if (item.aspect !== undefined && item.aspect <= 0)
				ctx.addIssue({ code: "custom", message: "video aspect must be positive" });
		}
		if (
			value.environment.splatAssetId !== undefined &&
			(!Object.hasOwn(value.assets, value.environment.splatAssetId) ||
				value.assets[value.environment.splatAssetId].kind !== "spz")
		) {
			ctx.addIssue({ code: "custom", message: "environment splatAssetId must reference an spz asset" });
		}
		for (const [id, item] of Object.entries(value.assets)) {
			for (const [level, ref] of Object.entries(item.lods)) {
				if (!ref) continue;
				const limit = level === "coarse" ? MAX_COARSE_BYTES : MAX_FINE_BYTES;
				if (ref.bytes > limit) ctx.addIssue({ code: "custom", message: `${id} ${level} asset exceeds byte cap` });
				if (ref.track !== `assets/${ref.sha256}`)
					ctx.addIssue({ code: "custom", message: `${id} ${level} track does not match digest` });
			}
		}
	});

export const statusSchema = z
	.object({
		tickHz: finite,
		demand: z.boolean(),
		parked: z.boolean(),
		equivalentVideoKbps: finite.nonnegative(),
		agents: z.record(
			z.string().min(1),
			z
				.object({
					mode: z.enum(["autonomous", "piloted"]),
					pilotId: z.string().min(1).optional(),
					estopped: z.boolean().optional(),
					sequence: z.number().int().positive().safe().optional(),
					timestamps: z
						.array(z.object({ label: z.literal("sent"), ts: z.number().nonnegative().safe() }).strict())
						.max(1)
						.optional(),
					workspaceClamped: z.boolean().optional(),
				})
				.strict(),
		),
	})
	.strict()
	.superRefine((value, ctx) => {
		if (value.tickHz < 0) ctx.addIssue({ code: "custom", message: "tickHz must be nonnegative" });
		for (const [id, agent] of Object.entries(value.agents)) {
			if (agent.mode === "piloted" && (!agent.pilotId || agent.sequence === undefined || !agent.timestamps?.length))
				ctx.addIssue({ code: "custom", message: `piloted agent ${id} is missing its lease echo` });
		}
	});

export const controlSchema = z.discriminatedUnion("type", [
	z
		.object({
			type: z.literal("ik_target"),
			sequence: z.number().int().positive().safe(),
			x: finite,
			y: finite,
			z: finite,
			gripper: finite,
			timestamps: z.tuple([z.object({ label: z.literal("sent"), ts: z.number().nonnegative().safe() }).strict()]),
		})
		.strict(),
	z
		.object({
			type: z.literal("drive"),
			sequence: z.number().int().positive().safe(),
			linear: finite,
			angular: finite,
			timestamps: z.tuple([z.object({ label: z.literal("sent"), ts: z.number().nonnegative().safe() }).strict()]),
		})
		.strict(),
	...(["estop", "reset_estop", "respawn"] as const).map((type) =>
		z
			.object({
				type: z.literal(type),
				sequence: z.number().int().positive().safe(),
				timestamps: z.tuple([z.object({ label: z.literal("sent"), ts: z.number().nonnegative().safe() }).strict()]),
			})
			.strict(),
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

function unitQuaternion(quat: readonly number[]): boolean {
	return quat.length === 4 && quat.every(Number.isFinite) && Math.hypot(...quat) > 0;
}

function normalizedQuat(values: readonly number[]): [number, number, number, number] {
	if (!unitQuaternion(values)) throw new Error("invalid quaternion");
	const length = Math.hypot(...values);
	return [values[0] / length, values[1] / length, values[2] / length, values[3] / length];
}

function decodeQuat(
	view: DataView,
	offset: number,
): { quatI16: [number, number, number, number]; quat: [number, number, number, number] } {
	const values = [
		view.getInt16(offset, true),
		view.getInt16(offset + 2, true),
		view.getInt16(offset + 4, true),
		view.getInt16(offset + 6, true),
	] as [number, number, number, number];
	if (values.some((value) => value === -32768) || Math.hypot(...values) === 0) throw new Error("invalid quaternion");
	return { quatI16: values, quat: normalizedQuat(values) };
}

function finiteValue(value: number, name: string): number {
	if (!Number.isFinite(value)) throw new Error(`invalid ${name}`);
	return value;
}

/** Decode one complete Stage v1 state frame, rejecting every malformed length and record. */
export function decodeState(input: ArrayBuffer | ArrayLike<number>): StateFrame {
	const bytes = input instanceof ArrayBuffer ? new Uint8Array(input) : Uint8Array.from(input);
	if (bytes.byteLength < 20) throw new Error("truncated");
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	if (view.getUint8(0) !== 1) throw new Error("bad version");
	const flags = view.getUint8(1);
	if ((flags & ~1) !== 0) throw new Error("invalid flags");
	if (view.getUint16(2, true) !== 0) throw new Error("invalid reserved bits");
	const manifestRevision = view.getUint32(4, true);
	const timestampUs = view.getBigUint64(8, true);
	const entityCount = view.getUint16(16, true);
	const cameraCount = view.getUint16(18, true);
	if (entityCount > MAX_ENTITIES) throw new Error("entity count overflow");
	if (cameraCount > MAX_CAMERAS) throw new Error("camera count overflow");
	const expected = 20 + 32 * entityCount + 36 * cameraCount;
	if (bytes.byteLength < expected) throw new Error("truncated record");
	if (bytes.byteLength > expected) throw new Error("trailing bytes");
	const entities: StateEntity[] = [];
	const ids = new Set<number>();
	let offset = 20;
	for (let index = 0; index < entityCount; index++) {
		const entityId = view.getUint32(offset, true);
		if (ids.has(entityId)) throw new Error("duplicate entity id");
		ids.add(entityId);
		const pos = [
			view.getFloat32(offset + 4, true),
			view.getFloat32(offset + 8, true),
			view.getFloat32(offset + 12, true),
		] as [number, number, number];
		for (const value of pos) finiteValue(value, "position");
		const quat = decodeQuat(view, offset + 16);
		const uniformScale = finiteValue(view.getFloat32(offset + 24, true), "scale");
		if (uniformScale <= 0) throw new Error("invalid scale");
		const entityFlags = view.getUint32(offset + 28, true);
		if ((entityFlags & ~1) !== 0) throw new Error("invalid entity flags");
		entities.push({ entityId, pos, ...quat, uniformScale, flags: entityFlags });
		offset += 32;
	}
	const cameras: StateCamera[] = [];
	const indices = new Set<number>();
	for (let index = 0; index < cameraCount; index++) {
		const cameraIndex = view.getUint16(offset, true);
		if (cameraIndex >= MAX_CAMERAS || indices.has(cameraIndex)) throw new Error("duplicate or invalid camera index");
		indices.add(cameraIndex);
		const cameraFlags = view.getUint16(offset + 2, true);
		if ((cameraFlags & ~1) !== 0) throw new Error("invalid camera flags");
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
		cameras.push({ cameraIndex, flags: cameraFlags, pos, ...quat, fovDeg, near, far });
		offset += 36;
	}
	return { version: 1, flags, keyframe: (flags & 1) !== 0, manifestRevision, timestampUs, entities, cameras };
}

/** Encode a state frame using normalized signed int16 quaternions. */
export function encodeState(
	frame: Omit<StateFrame, "version" | "keyframe"> & Partial<Pick<StateFrame, "version">>,
): Uint8Array {
	const flags = frame.flags ?? 0;
	if ((flags & ~1) !== 0) throw new Error("invalid flags");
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
		for (let index = 0; index < 4; index++) {
			const value = Math.sign(normalized[index]) * Math.round(Math.abs(normalized[index]) * 32767);
			if (value < -32767 || value > 32767) throw new Error("quaternion out of range");
			view.setInt16(at + index * 2, value, true);
		}
	};
	for (const entity of frame.entities) {
		view.setUint32(offset, entity.entityId, true);
		for (const [index, value] of entity.pos.entries())
			view.setFloat32(offset + 4 + index * 4, finiteValue(value, "position"), true);
		writeQuat(entity.quat, offset + 16);
		view.setFloat32(offset + 24, finiteValue(entity.uniformScale, "scale"), true);
		view.setUint32(offset + 28, entity.flags, true);
		offset += 32;
	}
	for (const camera of frame.cameras) {
		view.setUint16(offset, camera.cameraIndex, true);
		view.setUint16(offset + 2, camera.flags, true);
		for (const [index, value] of camera.pos.entries())
			view.setFloat32(offset + 4 + index * 4, finiteValue(value, "camera position"), true);
		writeQuat(camera.quat, offset + 16);
		view.setFloat32(offset + 24, camera.fovDeg, true);
		view.setFloat32(offset + 28, camera.near, true);
		view.setFloat32(offset + 32, camera.far, true);
		offset += 36;
	}
	return bytes;
}

export const decode = decodeState;
