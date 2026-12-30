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

`just sites-smoke` runs it against private dev servers and a private relay, under a CSP that refuses `blob:` worklets.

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

## OBS Browser Source

Use `moq.watch/<project>/<broadcast>?obs=1` for a dedicated, control-free stock OBS Studio 32+ Browser Source. OBS mode is enabled when `obs` is present except for `?obs=0` and `?obs=false`. The public watch page, publisher, and `moq.pub` Worker remain unchanged.

OBS authentication is fragment-only. Use `#jwt=<token>` for a credential. A `?jwt=` query is rejected so credentials do not enter the page URL, server navigation logs, or referrers. `@moq/net@0.22.3` may still append a token to the relay dial URL while it offers pre-07 drafts, so relay access logs and DevTools can expose that dial credential. Token-bearing relays use HTTPS, with HTTP allowed for `localhost`, `127.0.0.1`, and `[::1]` during local relay development. Try broadcasts mint and renew watch credentials without putting the token in the page URL. Invalid or conflicting relay overrides fail closed.

Dragging a `moq.watch/<project>/<broadcast>?obs=1&layer-name=…&layer-width=1920&layer-height=1080#jwt=…` link onto the OBS preview creates a Browser Source with that name and size. OBS consumes the `layer-*` hints and keeps the `#jwt=` fragment. The hints only apply on drop: when pasting a URL into an existing source, set its width and height yourself (OBS defaults to 800×600). They never affect broadcast selection, relay selection, or token minting.

- **Tick `Control audio via OBS`** in the source properties. OBS leaves it off for new and dropped sources, so audio skips the mixer until then. The page plays at unity gain.
- OBS shows the full URL, including `#jwt=`, in its drop confirmation and source properties, and saves it in the scene collection. Keep those off stream and use short-lived watch tokens.

The OBS page fills its viewport and has no loading chrome. It hides its canvas until `renderer.out.timestamp` contains a painted frame, stays transparent whenever the broadcast is offline, retries transient connection, GPU, and decoder failures within bounded budgets, and shows only fixed operator errors. URL, query, fragment, and token-shaped values are removed from diagnostics. When the network drops without a close, the last frame stays up until the connection times out (about 9 seconds), then the source turns transparent.

### Windows smoke check

Last run 2026-12-29 on stock OBS Studio 32.2.2 (CEF 127, RTX 5060 Ti, 60 fps canvas) with a clean portable profile. The page was `new.moq.watch`, serving the same `obs-*.js` bundle hash as this branch's staging build. The source was a live 1080p60 H.264 and AAC try broadcast through `cdn.kixel.wtf`.

| Check | Result |
| --- | --- |
| Playback and fill | 1920×1080 canvas in a 1920×1080 source, with all four corner markers visible |
| Drag and drop | Name, size, and `#jwt=` applied; playback started without further edits |
| Audio | -12.05 dBFS in the OBS meter for a -12.04 dBFS tone at a 0 dB fader |
| Hardware decode | `D3D11VideoDecoder` with browser hardware acceleration on |
| Software decode | `FFmpegVideoDecoder` with browser hardware acceleration off |
| Broadcast stops | Alpha 0 across the source in about 0.8 s, live again about 0.3 s after the publisher returns |
| Outage in a hidden scene | Recovered while still hidden: about 0.3 s after a publisher restart and 2 s after a CEF network block was lifted |
| Refused, malformed, empty, or `?jwt=` token | Fixed error only; correcting the URL restores playback |
| Token leaks | No token in the OBS log or CEF `debug.log`, including after failed dials. With remote debugging enabled, DevTools shows the page URL and the relay dial's `?jwt=` |

CEF exposed no WebGPU adapter, so this run rendered through Canvas2D and did not exercise GPU device-loss recovery, which is covered by the DOM tests.
