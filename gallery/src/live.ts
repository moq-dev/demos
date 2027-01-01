import * as Moq from "@moq/net";

/**
 * Show each badge while something is announced at or beneath its path.
 *
 * Only a visible page watches the relay. A hidden one keeps its badges, and showing it starts a fresh watch that
 * corrects them: what is running shows at once, and the rest hides when the relay has listed everything.
 */
export function showLive(connection: Pick<Moq.Connection, "announced">): void {
	const badges = [...document.querySelectorAll<HTMLElement>("[data-broadcast]")];
	const visible = new Moq.Signals.Signal(!document.hidden);
	const update = () => visible.set(!document.hidden);

	const page = new Moq.Signals.Effect();
	page.event(document, "visibilitychange", update);
	// A page kept for the back button is still visible when it is left.
	page.event(window, "pagehide", () => visible.set(false));
	page.event(window, "pageshow", update);

	page.run((watch) => {
		if (!watch.get(visible)) return;
		const announced = connection.announced();
		watch.cleanup(() => announced.close());

		const running = badges.map((badge) => ({
			badge,
			prefix: Moq.Path.from(badge.dataset.broadcast ?? ""),
			paths: new Set<string>(),
		}));
		watch.watch(announced.synced, (synced) => {
			if (synced) for (const { badge, paths } of running) badge.hidden = paths.size === 0;
		});
		watch.spawn(async () => {
			for await (const { kind, prefix: path } of announced) {
				for (const { badge, prefix, paths } of running) {
					if (Moq.Path.stripPrefix(prefix, path) === null) continue;
					if (kind === "present") paths.add(path);
					else paths.delete(path);
					badge.hidden = paths.size === 0;
				}
			}
		});
	});
}
