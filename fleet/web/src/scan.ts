export const STRIDE = 10;
const HEADER = 84;
export const MAX_POINTS = 1536;
export const MAX_SCAN = HEADER + MAX_POINTS * STRIDE;

/** Keep XYZ and return attributes interleaved for WebGL. See fleet/WIRE.md. */
export function decodeScan(bytes: Uint8Array) {
	if (bytes.length < HEADER || bytes.length > MAX_SCAN) return;
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
	if (view.getUint16(0, true) !== 1) return;
	const timestamp = view.getBigUint64(2, true);
	const count = view.getUint16(82, true);
	if (timestamp >= 1n << 53n || HEADER + count * STRIDE !== bytes.length) return;
	const values = Array.from({ length: 18 }, (_, i) => view.getFloat32(10 + i * 4, true));
	if (!values.every((v) => Math.abs(v) <= 1000)) return;
	const quaternion = values.slice(7, 11);
	const norm = quaternion.reduce((sum, v) => sum + v * v, 0);
	const fov = values[11];
	const min = values.slice(12, 15);
	const max = values.slice(15);
	if (norm < 0.99 || norm > 1.01 || fov <= 0 || fov >= 180 || !min.every((v, i) => v < max[i])) return;
	for (let i = HEADER + 8; i < bytes.length; i += STRIDE) if (bytes[i] > 2) return;
	return {
		timestamp,
		count,
		origin: values.slice(0, 3),
		yaw: values[3],
		camera: values.slice(4, 7),
		quaternion,
		fov,
		min,
		max,
		vertices: bytes.subarray(HEADER),
	};
}
export type Scan = NonNullable<ReturnType<typeof decodeScan>>;

/** Both canvases use the same world-space returns. They are already rotated and translated. */
export function returns(scan: Scan, plot: (x: number, y: number, z: number, surface: number) => void) {
	const { min, max, vertices } = scan;
	const minX = min[0],
		minY = min[1],
		minZ = min[2];
	const scaleX = (max[0] - minX) / 65535;
	const scaleY = (max[1] - minY) / 65535;
	const scaleZ = (max[2] - minZ) / 65535;
	for (let i = 0; i < vertices.length; i += STRIDE) {
		plot(
			minX + (vertices[i] | (vertices[i + 1] << 8)) * scaleX,
			minY + (vertices[i + 2] | (vertices[i + 3] << 8)) * scaleY,
			minZ + (vertices[i + 4] | (vertices[i + 5] << 8)) * scaleZ,
			vertices[i + 8],
		);
	}
}

/** Invert the captured camera transform. Godot looks down local -Z with vertical FOV. */
export function projector(scan: Scan, width: number, height: number) {
	const [x, y, z, w] = scan.quaternion;
	const k = 2 / (x * x + y * y + z * z + w * w);
	const focal = height / (2 * Math.tan((scan.fov * Math.PI) / 360));
	const cx = scan.camera[0],
		cy = scan.camera[1],
		cz = scan.camera[2];
	const m00 = 1 - k * (y * y + z * z),
		m01 = k * (x * y + z * w),
		m02 = k * (x * z - y * w);
	const m10 = k * (x * y - z * w),
		m11 = 1 - k * (x * x + z * z),
		m12 = k * (y * z + x * w);
	const m20 = -k * (x * z + y * w),
		m21 = -k * (y * z - x * w),
		m22 = k * (x * x + y * y) - 1;
	const halfW = width / 2,
		halfH = height / 2;
	return (a: number, b: number, c: number) => {
		const dx = a - cx,
			dy = b - cy,
			dz = c - cz;
		const depth = m20 * dx + m21 * dy + m22 * dz;
		if (depth < 0.05) return;
		const u = m00 * dx + m01 * dy + m02 * dz;
		const v = m10 * dx + m11 * dy + m12 * dz;
		const left = halfW + (focal * u) / depth;
		const top = halfH - (focal * v) / depth;
		if (left >= 0 && left < width && top >= 0 && top < height) return { left, top };
	};
}

/** Project every visible return into pixel coordinates without per-point object allocations. */
export function projectReturns(
	scan: Scan,
	width: number,
	height: number,
	plot: (left: number, top: number, surface: number) => void,
) {
	const { min, max, vertices } = scan;
	const [x, y, z, w] = scan.quaternion;
	const k = 2 / (x * x + y * y + z * z + w * w);
	const focal = height / (2 * Math.tan((scan.fov * Math.PI) / 360));
	const cx = scan.camera[0],
		cy = scan.camera[1],
		cz = scan.camera[2];
	const m00 = 1 - k * (y * y + z * z),
		m01 = k * (x * y + z * w),
		m02 = k * (x * z - y * w);
	const m10 = k * (x * y - z * w),
		m11 = 1 - k * (x * x + z * z),
		m12 = k * (y * z + x * w);
	const m20 = -k * (x * z + y * w),
		m21 = -k * (y * z - x * w),
		m22 = k * (x * x + y * y) - 1;
	const halfW = width / 2,
		halfH = height / 2;
	const minX = min[0] - cx,
		minY = min[1] - cy,
		minZ = min[2] - cz;
	const scaleX = (max[0] - min[0]) / 65535;
	const scaleY = (max[1] - min[1]) / 65535;
	const scaleZ = (max[2] - min[2]) / 65535;
	for (let i = 0; i < vertices.length; i += STRIDE) {
		const dx = minX + (vertices[i] | (vertices[i + 1] << 8)) * scaleX;
		const dy = minY + (vertices[i + 2] | (vertices[i + 3] << 8)) * scaleY;
		const dz = minZ + (vertices[i + 4] | (vertices[i + 5] << 8)) * scaleZ;
		const depth = m20 * dx + m21 * dy + m22 * dz;
		if (depth < 0.05) continue;
		const inv = focal / depth;
		const left = halfW + (m00 * dx + m01 * dy + m02 * dz) * inv;
		const top = halfH - (m10 * dx + m11 * dy + m12 * dz) * inv;
		if (left >= 0 && left < width && top >= 0 && top < height) plot(left, top, vertices[i + 8]);
	}
}

/** Allow one and a half video ticks of skew. A queued future sweep cannot displace a closer one. */
export function nearest(scans: Scan[], paintedUs?: number) {
	if (paintedUs === undefined) return;
	let best: Scan | undefined;
	let skew = 50_000;
	for (const scan of scans) {
		const distance = Math.abs(Number(scan.timestamp) - paintedUs);
		if (distance <= skew) {
			best = scan;
			skew = distance;
		}
	}
	return best;
}
