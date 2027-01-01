import "./element.ts";

const element = document.querySelector("moq-stage");
if (element) {
	const params = new URLSearchParams(location.search);
	if (params.has("fixture")) {
		const { fixture } = await import("./fixture.ts");
		const local = await fixture(params.get("fixture") === "still");
		element.connection = local.connection;
		Object.assign(window, { fixture: local, fixtureCommands: local.commands, reviseFixture: local.revise });
		window.addEventListener("pagehide", () => local.close(), { once: true });
	} else {
		element.broadcast = params.get("broadcast") ?? undefined;
		element.url = params.get("url") ?? import.meta.env.VITE_RELAY_URL;
	}
}
