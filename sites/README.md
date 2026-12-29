# moq.pub & moq.watch

Minimal browser publisher ([moq.pub](https://moq.pub)) and player ([moq.watch](https://moq.watch)) sites built on `@moq/publish` and `@moq/watch` (`@moq-demos/sites`).

```text
├── pub/     # moq.pub Vite app and wrangler.jsonc
├── watch/   # moq.watch Vite app and wrangler.jsonc
└── lib/     # Shared Cloudflare Worker, URL routing, QR/share links, try-API, and staging noindex headers
```

## URLs

- **`moq.pub/`** — mints a private broadcast via the try API, rewrites the address bar to `/<project>/<broadcast>?jwt=<publishToken>`, and displays a shareable watch link + QR code (stripping the publish token).
- **`moq.pub/<project>/<broadcast>`** — publishes directly to `<project>/<broadcast>`. Accepts `?source=camera|screen|file`, `?relay=<url>` or `?cloudflare=<label>` (shorthand for Cloudflare's relay host; mutually exclusive with `?relay=`), and `?jwt=<token>`.
- **`moq.watch/<project>/<broadcast>`** — plays `<project>/<broadcast>` (requesting a watch token from the try API when needed). Accepts `?relay=<url>` or `?cloudflare=<label>` (mutually exclusive), and `?jwt=<token>`.

The shared Worker (`lib/worker.ts`) redirects legacy `?project=…&name=…` links to path routes, falls back unmatched paths to `index.html`, and adds `X-Robots-Tag: noindex` when `NOINDEX` is set (staging).

## Commands

From the repository root:

```bash
just install
just pub-dev                 # Vite dev server for moq.pub (port 5174)
just watch-dev               # Vite dev server for moq.watch (port 5173)
just sites-build staging     # build staging (or `live`) + write _headers (staging only)
just sites-deploy staging    # build and deploy both Workers to staging (or `live`)
```

Vite tries the next free port when the default is busy. Set `PORT` to require a
specific port. Point the publisher's share links at your own watch server by
setting `PUBLIC_WATCH_URL` to its origin. For example, run these in two terminals.

```bash
PORT=5273 just watch-dev
PORT=5274 PUBLIC_WATCH_URL=http://localhost:5273 just pub-dev
```

Checks:

```bash
bun run --cwd sites check
bun run --cwd sites test
```

## Environments & deploy

Per-mode relay and API endpoints live in `.env.development`, `.env.staging`, and `.env.live`.

- **Staging** (`new.moq.pub`, `new.moq.watch`, `NOINDEX=true`): [Deploy Sites](../.github/workflows/deploy-sites.yml) publishes both sites on pushes to `main` that change the sites, shared UI, root package files, or the workflow itself.
- **Live** (`moq.pub`, `moq.watch`): run **Deploy Sites** with `sites_env=live` or run `just sites-deploy live` locally.

## OBS Browser Source

Use `moq.watch/<project>/<broadcast>?obs=1` for a dedicated, control-free stock OBS Studio 32+ Browser Source. OBS mode is enabled when `obs` is present except for `?obs=0` and `?obs=false`. The public watch page, publisher, and `moq.pub` Worker remain unchanged.

OBS authentication is fragment-only. Use `#jwt=<token>` for a credential. A `?jwt=` query is rejected so credentials do not enter the page URL, server navigation logs, or referrers. `@moq/net@0.22.3` may still append a token to the relay dial URL while it offers pre-07 drafts, so relay access logs and CEF network diagnostics can expose that dial credential. Token-bearing relays use HTTPS, with HTTP allowed for `localhost`, `127.0.0.1`, and `[::1]` during local relay development. Try broadcasts mint and renew watch credentials without putting the token in the page URL. Invalid or conflicting relay overrides fail closed.

OBS drag-and-drop hints `layer-name`, `layer-width`, and `layer-height` are accepted and do not affect broadcast selection, relay selection, or token minting. The Windows smoke check records whether OBS applies the hints when creating a Browser Source and preserves the fragment. The source keeps `Control audio via OBS` available, fills its viewport, and stays transparent until a decoded frame exists and whenever the broadcast is offline.

The OBS page has no loading chrome. It hides its canvas until `renderer.out.timestamp` contains a painted frame, retries transient connection, GPU, and decoder failures within bounded budgets, and shows only fixed operator errors. URL, query, fragment, and token-shaped values are removed from diagnostics.

The Windows smoke procedure used an unlocked Windows desktop with OBS Studio 32.2.2. The exact branch head was deployed to staging (`moq-watch-staging` version `00ffd440-bd50-4c79-99e7-dbef248e19c5`) before the run. `curl` confirmed both `/?obs=1` and a broadcast path returned the dedicated document with `Referrer-Policy: no-referrer`; OBS loaded that document in a Browser Source. Entering `?jwt=SECRET_TEST_TOKEN` showed the fixed fragment-auth error without echoing the value, and the Browser Source retained the `#jwt=` fragment and `layer-name`, `layer-width`, and `layer-height` hints when those values were entered directly. The source stayed transparent with no active broadcast, and OBS retained `Control audio via OBS`. OBS did not apply `layer-height=1080` automatically in the existing source, which stayed at its configured 600 px height. No live publisher broadcast was available on the host during this run, so live playback, drag/drop of a live URL, forced hardware/software decode, hidden-scene outage recovery, and CEF relay-log inspection remain unclaimed rather than inferred.
