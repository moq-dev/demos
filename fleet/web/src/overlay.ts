import { z } from "zod";

export const MAX_OVERLAY = 4096;
const coordinate = z.number().min(-1000).max(1000);
const xyz = z.tuple([coordinate, coordinate, coordinate]);
const schema = z
	.object({
		version: z.literal(1),
		type: z.literal("overlay"),
		agent: z
			.string()
			.min(1)
			.max(255)
			.refine((id) => id !== "." && id !== ".." && !id.includes("/") && new TextEncoder().encode(id).length <= 255),
		timestamp_us: z.int().nonnegative(),
		origin: xyz,
		yaw: z
			.number()
			.min(-Math.PI - 1e-5)
			.max(Math.PI + 1e-5),
		state: z.enum(["patrol", "passing", "yielding", "piloted"]),
		path: z.array(xyz).max(10),
		proximity: z.array(z.number().min(0).max(12)).length(12),
	})
	.refine(({ state, path }) => path.length === (state === "piloted" ? 0 : 10));
export type Overlay = z.infer<typeof schema>;

const decoder = new TextDecoder("utf-8", { fatal: true });
export function decodeOverlay(bytes: Uint8Array, agent: string): Overlay | undefined {
	if (bytes.length > MAX_OVERLAY) return;
	try {
		const result = schema.safeParse(JSON.parse(decoder.decode(bytes)));
		if (result.success && result.data.agent === agent) return result.data;
	} catch {
		// Invalid UTF-8 or incomplete JSON.
	}
}
