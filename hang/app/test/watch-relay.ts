import assert from "node:assert/strict";
import * as Clock from "@moq/clock";
import { Manual } from "@moq/clock/test";
import * as Moq from "@moq/net";
import { parseWatch } from "../src/protocol";
import * as Room from "../worker/room";

async function requestWatch(env: Room.Relay) {
	const response = await Room.route(new Request("http://localhost/room/a/watch", { method: "POST" }), env);
	assert(response?.ok);
	return parseWatch(await response.json());
}

// Let the real relay enforce expiry on its own clock. Only the Worker signs in the past.
async function expiring(env: Room.Relay) {
	const clock = new Manual();
	clock.stepWall(Clock.wall().sub(Clock.Duration.secs(Room.LIFETIME - 3)));
	const installed = clock.install();
	try {
		return await requestWatch(env);
	} finally {
		installed.close();
	}
}

async function awaitGrant(session: Moq.Connection.Session) {
	const current = session.auth.grant.peek();
	if (current) return current;
	return await new Promise<NonNullable<ReturnType<Moq.Connection.Session["auth"]["grant"]["peek"]>>>(
		(resolve, reject) => {
			const stop = session.auth.grant.subscribe((grant) => {
				if (!grant) return;
				stop();
				resolve(grant);
			});
			void session.closed.then((error) => {
				stop();
				reject(new Error(`viewer closed before grant arrived: ${String(error)}`, { cause: error }));
			});
		},
	);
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
	const publishTrack = (origin: Moq.Origin.Producer, path: string, value: number) => {
		const track = origin.route(Moq.Path.from(path)).broadcast.createTrack("test");
		assert(track);
		track.writeFrame({ timestamp: Moq.Time.Timestamp.unscaled(0), payload: Uint8Array.of(value) });
	};
	const offer = (path: string, value: number) => {
		const origin = new Moq.Origin.Producer();
		stack.defer(() => origin.close());
		publishTrack(origin, path, value);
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
	let roomAOrigin: Moq.Origin.Producer | undefined;
	for (const [room, value] of [
		["a", 1],
		["ab", 2],
	] as const) {
		const speaker = await Room.join(env, room, "guest/speaker");
		const origin = offer(path, value);
		if (room === "a") roomAOrigin = origin;
		await connect(speaker.relay, speaker.token, origin);
		const observer = await connect(speaker.relay, speaker.token);
		const announcements = observer.announced();
		assert.equal((await announcements.next())?.prefix, path);
		assert.equal(await read(observer, path), value);
		announcements.close();
	}
	assert(roomAOrigin);

	// Use a normal-lifetime token for functional confinement checks so CI load cannot race expiry.
	const grant = await requestWatch(env);
	// Dial one level above the room so both sibling names are addressable on this session.
	const viewer = await connect(new URL(".", grant.relay).href.replace(/\/$/, ""), grant.token);
	const listing = viewer.announced();
	assert.equal((await listing.next())?.prefix, `a/${path}`);
	// The grant arrives on its own stream, so it can land after the first announcement.
	const allowed = await awaitGrant(viewer);
	assert.equal(allowed.publish.size, 0);
	assert.equal(await read(viewer, `a/${path}`), 1);
	await assert.rejects(read(viewer, `ab/${path}`), { code: Moq.StreamCode.Unauthorized });

	// Lite 06 has no client-side AUTH grant filter. Offer a real broadcast with the watch token,
	// then publish a marker from the authorized speaker so the viewer observes announcements past
	// the attacker's attempt. Neither the fake path nor room ab may appear.
	const attacker = await connect(grant.relay, grant.token, offer("guest/fake/camera", 3), "moq-lite-06");
	assert.equal((await attacker.announced().next())?.prefix, path);
	const marker = "guest/speaker/marker";
	publishTrack(roomAOrigin, marker, 9);
	assert.equal((await listing.next())?.prefix, `a/${marker}`);
	assert.equal(await read(viewer, `a/${marker}`), 9);
	listing.close();

	// Mint a dedicated short-lived token right before testing expiry.
	const short = await expiring(env);
	const expiringViewer = await connect(short.relay, short.token);
	const expiringListing = expiringViewer.announced();
	await assert.rejects(
		async () => {
			for await (const event of expiringListing) {
				assert(event.prefix === path || event.prefix === marker, `unexpected prefix ${event.prefix}`);
			}
		},
		{ code: Moq.SessionCode.Expired },
	);
	const expired = async (session: Moq.Connection.Session) => {
		const error = await session.closed;
		assert(error instanceof Moq.Errors.Session && error.code === Moq.SessionCode.Expired, String(error));
	};
	await expired(expiringViewer);
	await expired(await connect(short.relay, short.token));
}
