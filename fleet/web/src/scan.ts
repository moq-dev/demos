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
