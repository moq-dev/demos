/** Browser half of the worker integration test. Relay real snapshots to FleetController and
 * send back the subscriptions to make on the Rust origin. No WebCodecs needed. */
import { createInterface } from "node:readline";
import { yieldNow } from "@moq/clock";
import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import { lend } from "../../../shared/test/lend.ts";
import { FleetController } from "../src/fleet.ts";
import type { FleetStatus } from "../src/schemas.ts";

const { origin, connection } = lend();
const status = origin.route(Moq.Path.from("fleet/status"));
const track = status.broadcast.createTrack("status", { timescale: Moq.Time.Timescale.MICRO });
const camera = origin.route(Moq.Path.from("fleet/car1/front.hang"));
const catalog = camera.broadcast.createTrack("catalog.json");
const hd = camera.broadcast.createTrack("hd");
if (!track || !catalog || !hd) throw new Error("duplicate track");
const producer = new Json.Snapshot.Producer<FleetStatus>({ track, deltas: false });
const controller = new FleetController({ connection });
for await (const line of createInterface({ input: process.stdin })) {
	const { snapshot, focus }: { snapshot: FleetStatus; focus: boolean } = JSON.parse(line);
	controller.setFocused(focus ? "car1" : undefined);
	producer.update(snapshot, Moq.Time.Timestamp.fromMicros(snapshot.seq));
	await yieldNow();
	if (controller.status.peek()?.seq !== snapshot.seq || !catalog.demand().wanted.peek())
		throw new Error("lost status or camera demand");
	const target = controller.player.in.video.target.peek()?.name;
	const hold = hd.demand().wanted.peek();
	if (target === "hd" && hold) throw new Error("HD hold outlived fallback");
	console.log(JSON.stringify({ target, hold }));
}
controller.close();
origin.close();
