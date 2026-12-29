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
just sites-deploy staging    # escape hatch: build and deploy both Workers to staging (or `live`) without the smoke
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

`smoke.ts` publishes a fake camera from one origin and plays it on the other in headless Chromium:

```bash
nix develop .#smoke --command bun run --cwd sites smoke https://new.moq.pub https://new.moq.watch --noindex
```

Pass `--relay <url>` to use a relay that allows anonymous `/anon` access instead of the try API, such as with local dev
servers, or `--read-only` to publish nothing.

## Environments & deploy

Per-mode relay and API endpoints live in `.env.development`, `.env.staging`, and `.env.live`.

- **Staging** (`new.moq.pub`, `new.moq.watch`, `NOINDEX=true`): [Deploy Sites](../.github/workflows/deploy-sites.yml) publishes both sites on pushes to `main` that change the sites, shared UI, root package files, the smoke helpers, or the workflow itself.
- **Live** (`moq.pub`, `moq.watch`): run **Deploy Sites** with `sites_env=live` or, to skip the smoke, `just sites-deploy live` locally.

The workflow uploads a version of each Worker that takes no traffic, runs the smoke on their preview URLs, and only then
promotes both to 100%. A failed smoke leaves visitors on the previous versions. To roll back, promote an earlier version of
the affected site:

```bash
nix develop .#web --command wrangler versions list --cwd sites --config watch/wrangler.jsonc --env live
nix develop .#web --command wrangler versions deploy <version-id>@100% --cwd sites --config watch/wrangler.jsonc --env live --yes
```
