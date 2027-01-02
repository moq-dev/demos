/** Render the site's HTML from the list of demos. */

import { type Demo, demos, local, type Page, RELAY } from "./demos.ts";

export const SITE = "https://demo.moq.dev";
const REPO = "https://github.com/moq-dev/demos";

/** The Vite config of a page that embeds a demo. Each demo plays its media through `@moq/watch`. */
const VITE = `import { media } from "@moq/demo-ui/vite-plugin-moq-assets";

export default { plugins: [media("@moq/watch")] };`;

const ENTITIES: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
const esc = (text: string) => text.replace(/[&<>"']/g, (char) => ENTITIES[char]);

const each = <T>(items: readonly T[], render: (item: T) => string) => items.map(render).join("");
const source = (directory: string) => `${REPO}/tree/main/${directory}`;
const isPage = (demo: Demo): demo is Page => demo.kind === "page";
const href = (demo: Demo) => (isPage(demo) ? `/${demo.slug}` : demo.href);
const poster = (demo: Demo) => `/posters/${demo.slug}.jpg`;

const pages = demos.filter(isPage);
const featured = pages[0];

/** The element's tag as a page on another site would write it. */
function embed(demo: Page, attributes: Record<string, string>): string {
	const all = Object.entries({ ...attributes, ...demo.attributes });
	return `<${demo.tag}${each(all, ([name, value]) => ` ${name}${value && `="${esc(value)}"`}`)}></${demo.tag}>`;
}

interface Meta {
	title: string;
	description: string;
	/** Unset for the 404 page, which has no address of its own. */
	path?: string;
	image: string;
	current?: Page;
	/** Omit the JS entrypoint on static pages such as 404.html. Defaults to true. */
	script?: boolean;
}

function layout({ title, description, path, image, current, script = true }: Meta, body: string): string {
	const url = path === undefined ? undefined : esc(SITE + path);
	return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
<meta name="theme-color" content="#0f172a">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(description)}">
<meta property="og:image" content="${SITE}${image}">
<meta name="twitter:card" content="summary_large_image">
${url ? `<link rel="canonical" href="${url}">\n<meta property="og:url" content="${url}">` : '<meta name="robots" content="noindex">'}
<link rel="icon" type="image/svg+xml" href="/favicon.svg">
<link rel="alternate" type="application/json" title="Every demo" href="/demos.json">
<link rel="stylesheet" href="/src/style.css">
</head>
<body>
<header class="bar">
<a class="brand" href="/"><img src="/favicon.svg" alt="" width="28" height="28">MoQ Demos</a>
<nav aria-label="Demos">${each(pages, (demo) => `<a href="/${demo.slug}"${demo === current ? ' aria-current="page"' : ""}>${esc(demo.title)}</a>`)}</nav>
<a class="out" href="https://moq.dev">moq.dev</a>
<a class="out" href="${REPO}">GitHub</a>
</header>
${body}
${script ? '<script type="module" src="/src/main.ts"></script>\n' : ""}</body>
</html>
`;
}

const badge = (demo: Demo) =>
	demo.broadcast ? `<span class="live" data-broadcast="${esc(demo.broadcast)}" hidden>Live</span>` : "";

function card(demo: Demo): string {
	const host = isPage(demo) ? "" : `<span class="host">${new URL(demo.href).hostname}</span>`;
	return `<li><a class="card" href="${esc(href(demo))}">
<img src="${poster(demo)}" alt="" width="1280" height="720" loading="lazy">
<h2>${esc(demo.title)}${badge(demo)}${host}</h2>
<p>${esc(demo.summary)}</p>
</a></li>`;
}

function index(relay: string): string {
	const description = "Live, open source demos of Media over QUIC.";
	return layout(
		{ title: "MoQ Demos", description, path: "/", image: poster(featured) },
		`<main class="index">
<h1>Demos</h1>
<p class="lede">Click on any of them. That's what they're here for. Everything is open source!</p>
<section class="featured" aria-labelledby="featured">
${embed(featured, { url: relay, compact: "", paused: "", style: `--poster: url(${poster(featured)})` })}
<div>
<h2 id="featured">${esc(featured.title)}${badge(featured)}</h2>
<p>${esc(featured.summary)}</p>
<a class="button" href="/${featured.slug}">Open ${esc(featured.title)}</a>
</div>
</section>
<ul class="cards">${each(
			demos.filter((demo) => demo !== featured),
			card,
		)}</ul>
<section class="local" aria-labelledby="local">
<h2 id="local">Run these yourself</h2>
<ul>${each(local, (demo) => `<li><a href="${source(demo.source)}">${esc(demo.title)}</a> ${esc(demo.summary)}</li>`)}</ul>
</section>
</main>`,
	);
}

function page(demo: Page, relay: string): string {
	const snippet = `<script type="module">
  import { assets } from "@moq/watch";

  assets("/assets/");
  await import("${demo.package}/element");
</script>

${embed(demo, { url: RELAY })}`;
	return layout(
		{
			title: `${demo.title} · MoQ Demos`,
			description: demo.summary,
			path: `/${demo.slug}`,
			image: poster(demo),
			current: demo,
		},
		`<main class="demo demo--${demo.slug}">
<div class="stage">${embed(demo, { url: relay })}<moq-watch-support show="error"></moq-watch-support></div>
<div class="about">
<section><h1>${esc(demo.title)}</h1><p>${esc(demo.summary)}</p>
<p><a href="${source(demo.source)}">Source code</a></p></section>
<section><h2>Controls</h2><ul>${each(demo.controls, (item) => `<li>${esc(item)}</li>`)}</ul></section>
<section><h2>How it works</h2><ul>${each(demo.facts, (item) => `<li>${esc(item)}</li>`)}</ul></section>
<section class="embed"><h2>Put it on your site</h2>
<pre><code>bun add ${esc(demo.package)} @moq/demo-ui @moq/watch</code></pre>
<pre><code>${esc(snippet)}</code></pre>
<p>Serve the audio files from <code>/assets/</code>. A strict CSP needs them there, and so do browsers that can't decode audio themselves. In <code>vite.config.ts</code>:</p>
<pre><code>${esc(VITE)}</code></pre>
<p><a href="${REPO}/blob/main/shared/ui/EMBED.md#host-media-under-a-strict-csp">Embedding guide</a></p></section>
</div>
</main>`,
	);
}

/** Every HTML file of the site, whose demos connect to `relay`. */
export function render(relay: string): Map<string, string> {
	const files = new Map(pages.map((demo) => [`${demo.slug}.html`, page(demo, relay)]));
	files.set("index.html", index(relay));
	files.set(
		"404.html",
		layout(
			{ title: "Not found · MoQ Demos", description: "No such demo.", image: poster(featured), script: false },
			'<main class="index"><h1>Not found</h1><p class="lede">There is no demo here. <a href="/">See all of them</a>.</p></main>',
		),
	);
	return files;
}

/** The live demos, for agents and other sites. */
export function json(): string {
	const list = demos.map((demo) => ({
		title: demo.title,
		summary: demo.summary,
		url: new URL(href(demo), SITE).href,
		source: source(demo.source),
		image: SITE + poster(demo),
		...(isPage(demo) ? { package: demo.package } : {}),
	}));
	return `${JSON.stringify(list, undefined, "\t")}\n`;
}
