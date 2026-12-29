import { z } from "zod";

export const AgentKindSchema = z.enum(["car", "robot", "drone"]);
export const LeaseModeSchema = z.enum(["autonomous", "piloted"]);
export const CameraStateSchema = z.enum(["ok", "sd_fallback", "unavailable"]);
const finite = z.number().finite();

export const FleetStatusSchema = z.object({
	version: z.literal(1),
	seq: z.number().int().nonnegative(),
	timestamp_us: z.number().nonnegative(),
	parked: z.boolean(),
	capacity: z.object({
		hd_active: z.number().int().nonnegative(),
		hd_max: z.number().int().nonnegative().nullable(),
		sd_active: z.number().int().nonnegative(),
		sd_max: z.number().int().nonnegative().nullable(),
		degraded: z.boolean(),
	}),
	agents: z.array(
		z.object({
			id: z.string().min(1),
			kind: AgentKindSchema,
			cameras: z.array(z.object({ id: z.string().min(1), video_state: CameraStateSchema })),
			pose: z.object({ x: finite, y: finite, z: finite, yaw: finite, pitch: finite, roll: finite, speed: finite }),
			lease: z.object({
				mode: LeaseModeSchema,
				driver_id: z.string().nullable(),
				estopped: z.boolean(),
				cmd_seq: z.number().int().nonnegative().nullable(),
				cmd_sent_ms: z.number().nonnegative().nullable(),
			}),
		}),
	),
});
export type FleetStatus = z.infer<typeof FleetStatusSchema>;
export type FleetAgent = FleetStatus["agents"][number];
export type AgentKind = z.infer<typeof AgentKindSchema>;
export type ControlInput =
	| { type: "control"; seq: number; sent_ms: number; kind: "car"; throttle: number; steer: number; brake: number }
	| { type: "control"; seq: number; sent_ms: number; kind: "robot"; linear: number; angular: number }
	| {
			type: "control";
			seq: number;
			sent_ms: number;
			kind: "drone";
			vx: number;
			vy: number;
			vz: number;
			yaw_rate: number;
	  }
	| { type: "release" | "respawn"; seq: number; sent_ms: number }
	| { type: "estop"; seq: number; sent_ms: number; active: boolean };

export function parseFleetStatus(value: unknown): FleetStatus {
	return FleetStatusSchema.parse(value);
}
export function leaseState(agent: FleetAgent, viewer?: string): "autonomous" | "piloted" | "spectator" {
	if (agent.lease.mode === "autonomous" || agent.lease.driver_id == null) return "autonomous";
	return agent.lease.driver_id === viewer ? "piloted" : "spectator";
}
export function controlRtt(agent: FleetAgent, sentAt = Date.now()): number | undefined {
	if (agent.lease.cmd_seq == null || agent.lease.cmd_sent_ms == null) return undefined;
	return Math.max(0, sentAt - agent.lease.cmd_sent_ms);
}
