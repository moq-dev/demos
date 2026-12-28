import type { GameStatus } from "./schemas.ts";

// Blue through red to yellow, away from the accents marking our own input: Midnight Tide's cyan (191)
// and moq.dev's green (142). Light colors, for dark chips.
function color(id: string) {
	let hash = 0;
	for (let i = 0; i < id.length; i++) hash = (Math.imul(hash, 31) + id.charCodeAt(i)) >>> 0;
	return `hsl(${(215 + ((Math.imul(hash, 137) >>> 0) % 200)) % 360} 95% 74%)`;
}

/** Split immediate local input from server-reported remote holds, for a viewer playing `controller`. */
export function players(
	status: GameStatus | undefined,
	viewerId: string | undefined,
	heldButtons: readonly string[],
	previous?: ReadonlySet<string>,
	controller = 0,
) {
	// A new route can open before status drops the old one. Retain only routes still
	// visible in latency (which includes idle players), plus the latest local route.
	const ids = Object.keys(status?.latency ?? {});
	const localIds = new Set(ids.filter((id) => previous?.has(id)));
	if (viewerId !== undefined) localIds.add(viewerId);
	const others = ids.filter((id) => !localIds.has(id)).length;

	// Which controller each viewer plays. Everyone shares the only one of a game that has no choice.
	const slots = Object.entries(status?.slots ?? {}).map(([slot, viewers]) => ({
		slot: Number(slot),
		ids: Object.keys(viewers).filter((id) => !localIds.has(id)),
	}));
	const slotOf = new Map(slots.flatMap(({ slot, ids }) => ids.map((id) => [id, slot] as const)));
	const remote = Object.entries(status?.inputs ?? {})
		.filter(([id, buttons]) => !localIds.has(id) && buttons.length > 0)
		.map(([id, buttons]) => ({ id, color: color(id), buttons, controller: slotOf.get(id) ?? 0 }));
	const sharing = (slot: number) => slots.find((entry) => entry.slot === slot)?.ids.length ?? 0;
	// The server drops an idle viewer, so its word decides whether this one is playing.
	const joined = ids.length > others;

	return {
		localIds,
		total: others + Number(ids.length > others),
		others,
		remote,
		/** How many players a controller has, counting this viewer on the one it picked. */
		count: (slot: number) => sharing(slot) + Number(joined && slot === controller),
		/** How many other players are on the controller this viewer picked. */
		sharing: sharing(controller),
		button: (name: string) => ({
			selfPressed: heldButtons.includes(name),
			otherPlayers: remote.filter((player) => player.controller === controller && player.buttons.includes(name)),
			// A legacy union can include our own delayed key-up, even with other players present.
			combined: others > 0 && status?.inputs === undefined && !!status?.buttons.includes(name),
		}),
	};
}
