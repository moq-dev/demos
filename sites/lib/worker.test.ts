import { expect, test } from "bun:test";
import { routing } from "./dev";
import worker, { createWorker } from "./worker";

const env = (NOINDEX?: boolean) => ({
	NOINDEX,
	ASSETS: {
		fetch: async (request: Request) => {
			const path = new URL(request.url).pathname;
			if (path === "/" || path === "/obs") return new Response(`<h1>${path}</h1>`);
			return new Response("not found", { status: 404 });
		},
	},
});

test("marks every response noindex on staging only", async () => {
	for (const path of ["/", "/demo/bbb.hang", "/?project=demo&name=bbb.hang"]) {
		const live = await worker.fetch(new Request(`https://moq.watch${path}`), env());
		const staging = await worker.fetch(new Request(`https://new.moq.watch${path}`), env(true));
		expect(live.headers.get("x-robots-tag")).toBeNull();
		expect(staging.headers.get("x-robots-tag")).toBe("noindex");
		expect(staging.status).toBe(live.status);
		expect(staging.headers.get("location")).toBe(live.headers.get("location"));
	}
});

test("watch OBS routes root and broadcasts to obs without redirecting canonical HTML", async () => {
	const obs = createWorker({ obs: true });
	for (const path of [
		"/?obs=1",
		"/?obs",
		"/demo/bbb.hang?obs=1",
		"/demo?obs=1",
		"/missing?obs=1",
		"/?project=demo&name=bbb.hang&obs=1",
	]) {
		const response = await obs.fetch(new Request(`https://moq.watch${path}`), env());
		expect(response.status).toBe(path.startsWith("/?project") ? 302 : 200);
		expect(response.headers.get("referrer-policy")).toBe("no-referrer");
	}
	for (const path of ["/?obs=0", "/?obs=false"]) {
		const response = await obs.fetch(new Request(`https://moq.watch${path}`), env());
		expect(response.headers.get("referrer-policy")).toBeNull();
	}
	const pub = await worker.fetch(new Request("https://moq.pub/?obs=1"), env());
	expect(await pub.text()).toContain("/");
	expect(pub.headers.get("referrer-policy")).toBeNull();
});

test("OBS routing bypasses Cloudflare's HTML trailing-slash redirects", async () => {
	const paths: string[] = [];
	const obs = createWorker({ obs: true });
	const assets = {
		fetch: async (request: Request) => {
			const path = new URL(request.url).pathname;
			paths.push(path);
			if (path === "/obs.html" || path === "/index.html")
				return new Response(null, { status: 307, headers: { Location: path === "/obs.html" ? "/obs" : "/" } });
			if (path === "/" || path === "/obs") return new Response("page");
			return new Response("not found", { status: 404 });
		},
	};
	const root = await obs.fetch(new Request("https://moq.watch/?obs=1"), { ASSETS: assets });
	const broadcast = await obs.fetch(new Request("https://moq.watch/demo/name.hang?obs=1"), { ASSETS: assets });
	expect(root.status).toBe(200);
	expect(broadcast.status).toBe(200);
	expect(root.headers.get("referrer-policy")).toBe("no-referrer");
	expect(broadcast.headers.get("referrer-policy")).toBe("no-referrer");
	expect(paths).toEqual(["/obs", "/demo/name.hang", "/obs"]);
	for (const path of ["/obs.html", "/index.html"]) {
		const response = await obs.fetch(new Request(`https://moq.watch${path}?obs`), { ASSETS: assets });
		expect(response.status).toBe(307);
		expect(response.headers.get("referrer-policy")).toBe("no-referrer");
	}
});

test("Vite dispatches only OBS navigations to obs.html", () => {
	type Request = { url?: string; headers: { accept?: string } };
	type Response = { setHeader: (name: string, value: string) => void };
	type Middleware = (req: Request, res: Response, next: () => void) => void;
	let middleware: Middleware | undefined;
	const plugin = routing({ obs: true });
	const configureServer = plugin.configureServer as ((server: unknown) => void) | undefined;
	configureServer?.({
		middlewares: { use: (fn: Middleware) => (middleware = fn) },
	} as unknown as { middlewares: { use: (fn: Middleware) => void } });
	expect(middleware).toBeDefined();
	const dispatch = (url: string, accept = "text/html") => {
		const headers = new Map<string, string>();
		const req: Request = { url, headers: { accept } };
		const res: Response = { setHeader: (name, value) => headers.set(name.toLowerCase(), value) };
		let next = false;
		middleware?.(req, res, () => {
			next = true;
		});
		return { req, headers, next };
	};
	expect(dispatch("/demo/name.hang?obs=1").req.url).toBe("/obs.html");
	expect(dispatch("/demo/name.hang?obs=1").headers.get("referrer-policy")).toBe("no-referrer");
	expect(dispatch("/demo/name.hang?obs").req.url).toBe("/obs.html");
	expect(dispatch("/demo/name.hang?obs=0").req.url).toBe("/");
	expect(dispatch("/demo/name.hang?obs=false").req.url).toBe("/");
	expect(dispatch("/logo.svg?obs=1", "image/svg+xml").next).toBe(true);
});
