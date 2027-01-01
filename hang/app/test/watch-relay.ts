import assert from "node:assert/strict";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { parseWatch } from "../src/protocol";
import * as Room from "../worker/room";

// Let the real relay enforce expiry on its own clock. Only the Worker signs in the past.
async function expiring(env: Room.Relay) {
	const clock = new Manual();
	clock.stepWall(Clock.wall().sub(Clock.Duration.secs(Room.LIFETIME - 5)));
	const installed = clock.install();
	try {
		const response = await Room.route(new Request("http://localhost/room/a/watch", { method: "POST" }), env);
		assert(response?.ok);
		return parseWatch(await response.json());
	} finally {
		installed.close();
	}
}

export async function watchRelay(env: Room.Relay) {
	using stack = new DisposableStack();
	const connect = async (url: string, token: string, publish?: Moq.Origin.Producer, version = "moq-lite-07") => {
		const session = await Moq.Connection.connect({
			url: new URL(url),
			tokens: [token],
			publish: publish?.consume(),
			versions: [version],
		});
		stack.defer(() => session.abort());
		return session;
	};
	const offer = (path: string, value: number) => {
		const origin = new Moq.Origin.Producer();
		stack.defer(() => origin.close());
		const track = origin.route(Moq.Path.from(path)).broadcast.createTrack("test");
		assert(track);
		track.writeFrame({ timestamp: Moq.Time.Timestamp.unscaled(0), payload: Uint8Array.of(value) });
		return origin;
	};

	const read = async (session: Moq.Connection.Session, name: string) => {
		const broadcast = session.consumeBroadcast?.(name);
		assert(broadcast);
		const sub = broadcast.track("test").subscribe();
		try {
			const group = await sub.recvGroup();
			return (await group?.readFrame())?.payload[0];
		} finally {
			sub.close();
			broadcast.close();
		}
	};

	// Same path, different payloads. Prove both rooms are live before attempting a forbidden read.
	const path = "guest/speaker/camera";
	for (const [room, value] of [
		["a", 1],
		["ab", 2],
	] as const) {
		const speaker = await Room.join(env, room, "guest/speaker");
		await connect(speaker.relay, speaker.token, offer(path, value));
		const observer = await connect(speaker.relay, speaker.token);
		const announcements = observer.announced();
		assert.equal((await announcements.next())?.prefix, path);
		assert.equal(await read(observer, path), value);
		announcements.close();
	}

	const grant = await expiring(env);
	// Dial one level above the room so both sibling names are addressable on this session.
	const viewer = await connect(new URL(".", grant.relay).href.replace(/\/$/, ""), grant.token);
	const listing = viewer.announced();
	assert.equal((await listing.next())?.prefix, `a/${path}`);
	// The grant arrives on its own stream, so it can land after the first announcement.
	let allowed = viewer.auth.grant.peek();
	while (!allowed) allowed = await viewer.auth.grant.changed();
	assert.equal(allowed.publish.size, 0);
	assert.equal(await read(viewer, `a/${path}`), 1);
	await assert.rejects(read(viewer, `ab/${path}`), { code: Moq.StreamCode.Unauthorized });

	// Lite 06 has no client-side AUTH grant filter. Offer a real broadcast with the watch token
	// and keep reading the entire listing until expiry. Neither that path nor room ab may appear.
	const attacker = await connect(grant.relay, grant.token, offer("guest/fake/camera", 3), "moq-lite-06");
	assert.equal((await attacker.announced().next())?.prefix, path);
	await assert.rejects(
		async () => {
			for await (const event of listing) assert.equal(event.prefix, `a/${path}`);
		},
		{ code: Moq.SessionCode.Expired },
	);
	const expired = async (session: Moq.Connection.Session) => {
		const error = await session.closed;
		assert(error instanceof Moq.Errors.Session && error.code === Moq.SessionCode.Expired, String(error));
	};
	await expired(viewer);
	await expired(await connect(grant.relay, grant.token));
}
