/** A page whose fleet plays from a status published here, so its layout needs no simulator or relay. */
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { lend } from "../../../shared/test/lend.ts";
import "../src/element.ts";
import type { AgentKind, FleetStatus } from "../src/embed.ts";

/** Mount a fleet in a column `width` pixels wide, with an agent of `kind` first. */
export function mount(width: number, kind: AgentKind, compact: boolean): void {
	const { connection, origin } = lend();
	const track = origin
		.route(Moq.Path.from("fleet/status"))
		.broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
	if (!track) throw new Error("the status track already exists");
	const kinds: AgentKind[] = [
		kind,
		...Array.from({ length: 15 }, (_, i) => (["car", "robot", "drone"] as const)[i % 3]),
	];
	const status: FleetStatus = {
		version: 1,
		seq: 1,
		timestamp_us: 1,
		parked: false,
		// The longest HUD line.
		capacity: { hd_active: 2, hd_max: 2, sd_active: 2, sd_max: 2, degraded: true },
		agents: kinds.map((kind, i) => ({
			id: `${kind}-${String(i).padStart(2, "0")}`,
			kind,
			cameras: [{ id: "front", video_state: "ok" }],
			pose: { x: 0, y: 0, z: 0, yaw: 0, pitch: 0, roll: 0, speed: 3 },
			lease: { mode: "autonomous", driver_id: null, estopped: false, cmd_seq: null, cmd_sent_ms: null },
		})),
	};
	new Json.Snapshot.Producer<FleetStatus>({ track, deltas: false }).update(status, Moq.Time.Timestamp.fromMicros(1));
	const column = document.createElement("div");
	column.style.width = `${width}px`;
	const fleet = document.createElement("moq-fleet");
	fleet.compact = compact;
	fleet.connection = connection;
	column.append(fleet);
	document.body.style.margin = "0";
	document.body.replaceChildren(column);
}
