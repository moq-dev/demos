/** A page whose fleet plays from a status published here, so its layout needs no simulator or relay. */
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { lend } from "../../../shared/test/lend.ts";
import overlays from "../../fixtures/overlay.json";
import "../src/element.ts";
import type { AgentKind, FleetStatus } from "../src/embed.ts";
import yard from "../src/yard_layout.json";

let demand: () => boolean[];
export let sendRadar: () => void;
export function sensorDemand() {
	return demand();
}

let snapshot: (driver: string | null) => void;
export function spectate() {
	snapshot("other-driver");
}

/** Mount a fleet in a column `width` pixels wide, with an agent of `kind` first. */
export function mount(width: number, kind: AgentKind, compact: boolean): void {
	const { connection, origin } = lend();
	const track = origin
		.route(Moq.Path.from("fleet/status"))
		.broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
	if (!track) throw new Error("the status track already exists");
	const agents = Object.entries(yard.agents).sort(
		([a], [b]) => Number(b.startsWith(kind)) - Number(a.startsWith(kind)),
	);
	const status: FleetStatus = {
		version: 1,
		seq: 1,
		timestamp_us: 1,
		parked: false,
		// The longest HUD line.
		capacity: { hd_active: 2, hd_max: 2, sd_active: 2, sd_max: 2, degraded: true },
		agents: agents.map(
			(
				[
					id,
					{
						home: [x, y, z],
						cameras,
						sensors,
					},
				],
				i,
			) => ({
				id,
				kind: id.split("-")[0] as AgentKind,
				cameras: cameras.map((id) => ({
					id,
					video_state: i === 0 ? "ok" : i === 1 ? "unavailable" : i === 2 ? "sd_fallback" : "ok",
				})),
				sensors: sensors.map((id) => ({ id, active: false })),
				pose: { x: i === 3 ? -40.9 : x, y, z: i === 3 ? 28.9 : z, yaw: (i * Math.PI) / 4, pitch: 0, roll: 0, speed: 3 },
				lease: {
					mode: i === 3 ? "piloted" : "autonomous",
					driver_id: i === 3 ? "visitor" : null,
					cmd_seq: null,
					cmd_sent_ms: null,
				},
			}),
		),
	};
	const route = origin.route(Moq.Path.from("fleet", status.agents[0].id, "sensors")).broadcast;
	const lidar = route.createTrack("lidar")?.demand().wanted;
	const overlay = route.createTrack("overlay", { timescale: Moq.Time.Timescale.MICRO });
	const radar = overlay?.demand().wanted;
	demand = () => [!!lidar?.peek(), !!radar?.peek()];
	let time = 1;
	sendRadar = () => {
		const first = status.agents[0];
		const frame = {
			...overlays.valid[first.lease.mode === "piloted" ? 1 : 0],
			agent: first.id,
			origin: [first.pose.x, first.pose.y, first.pose.z],
			yaw: first.pose.yaw,
			timestamp_us: ++time,
		};
		overlay?.writeFrame({
			timestamp: Moq.Time.Timestamp.fromMicros(time),
			payload: new TextEncoder().encode(JSON.stringify(frame)),
		});
	};
	const producer = new Json.Snapshot.Producer<FleetStatus>({ track, deltas: false });
	snapshot = (driver) => {
		const first = status.agents[0];
		first.lease = { ...first.lease, mode: driver ? "piloted" : "autonomous", driver_id: driver };
		// Place the selected agent against the south wall while spectating.
		if (driver === "other-driver") first.pose.z = 29;
		first.pose.speed = driver ? 12.7 : 3;
		first.pose.y = driver ? 18.2 : first.pose.y;
		status.seq++;
		producer.update(status, Moq.Time.Timestamp.fromMicros(status.seq));
	};
	snapshot(null);
	const announced = origin.announced(Moq.Path.from("viewer/fleet", status.agents[0].id));
	void (async () => {
		for (;;) {
			const next = await announced.next();
			if (!next) return;
			snapshot(next.kind === "absent" ? null : (next.prefix.split("/").at(-1) ?? null));
		}
	})();
	const column = document.createElement("div");
	column.style.width = `${width}px`;
	const fleet = document.createElement("moq-fleet");
	fleet.compact = compact;
	fleet.connection = connection;
	column.append(fleet);
	document.body.style.margin = "0";
	document.body.replaceChildren(column);
}
