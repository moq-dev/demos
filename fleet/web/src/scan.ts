export const STRIDE = 10;
const HEADER = 84;
export const MAX_SCAN = HEADER + 1536 * STRIDE;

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
	const view = new DataView(vertices.buffer, vertices.byteOffset, vertices.length);
	const scale = max.map((v, i) => (v - min[i]) / 65535);
	for (let i = 0; i < vertices.length; i += STRIDE) {
		plot(
			min[0] + view.getUint16(i, true) * scale[0],
			min[1] + view.getUint16(i + 2, true) * scale[1],
			min[2] + view.getUint16(i + 4, true) * scale[2],
			vertices[i + 8],
		);
	}
}

/** Invert the captured camera transform. Godot looks down local -Z with vertical FOV. */
export function projector(scan: Scan, width: number, height: number) {
	const [x, y, z, w] = scan.quaternion;
	const k = 2 / (x * x + y * y + z * z + w * w);
	const focal = height / (2 * Math.tan((scan.fov * Math.PI) / 360));
	return (a: number, b: number, c: number) => {
		const dx = a - scan.camera[0],
			dy = b - scan.camera[1],
			dz = c - scan.camera[2];
		const depth = -(dz + k * ((x * z + y * w) * dx + (y * z - x * w) * dy - (x * x + y * y) * dz));
		if (depth < 0.05) return;
		const u = dx + k * (-(y * y + z * z) * dx + (x * y + z * w) * dy + (x * z - y * w) * dz);
		const v = dy + k * ((x * y - z * w) * dx - (x * x + z * z) * dy + (y * z + x * w) * dz);
		const left = width / 2 + (focal * u) / depth;
		const top = height / 2 - (focal * v) / depth;
		if (left >= 0 && left < width && top >= 0 && top < height) return { left, top };
	};
}

/** Allow one and a half video ticks of skew. A queued future sweep cannot displace a closer one. */
export function nearest(scans: Scan[], paintedUs?: number, drawn?: Scan) {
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
	// At full demand the next sweep is eleven 30 Hz ticks away. Hold a
	// previously matched picture across that gap, never an unmatched one.
	if (!best && drawn && scans.includes(drawn)) {
		const age = paintedUs - Number(drawn.timestamp);
		if (age >= 0 && age <= 400_000) return drawn;
	}
	return best;
}
