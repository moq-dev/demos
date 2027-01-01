# Hang

Real-time spatial conferencing built on [Media over QUIC](https://moq.dev) with zero WebRTC. Try it at [hang.live](https://hang.live).

Share `https://hang.live/@room?watch` with **Copy watch link**. Viewers see and hear the room without prompting for devices or appearing in the call. **Join call** opens the usual private preview. Anyone with either link can choose either mode.

See [`VISION.md`](VISION.md) for product goals and anti-goals.

## Structure

```text
├── app/
│   ├── src/      # SolidJS + Vite + Tailwind CSS v4 frontend and WebGL2 room renderer (@hang/live)
│   ├── worker/   # Stateless Cloudflare Worker signing /room/:room/{join,watch,external}
│   └── dev/      # Vite middleware running the Worker's room-token routes in local dev
└── dev/          # Local moq-relay config (root.toml) and auth helper recipes
```

Media streams over WebTransport via published `@moq/*` packages from npm, through [cdn.kixel.ai](https://cdn.kixel.ai) in production and a local `moq-relay` in development.

## Local development

From the repository root (inside `nix develop` or via `direnv`):

```bash
just install
just -f hang/dev/justfile
```

The default recipe runs the relay, auth verifier and `just hang-dev` together. The latter starts the Vite dev server on the first free port starting at `1420` with local `/room/*` token signing middleware (`app/dev/room-tokens.ts`). By default (`app/wrangler.jsonc`), dev tokens target `http://localhost:4443` under prefix `demo` and sign with `hang/dev/root.jwk` (override via `RELAY_URL`, `RELAY_PREFIX`, and `RELAY_SECRET`).

The Nix shell provides `moq` and `moq-relay`. To run the services separately:

```bash
just -f hang/dev/justfile auth-key   # generates hang/dev/root.jwk
just -f hang/dev/justfile root       # moq-relay on :4443 using hang/dev/root.toml
just -f hang/dev/justfile auth       # moq auth verifier on 127.0.0.1:4440
```

For a separate session, set these variables in the shell that launches the three commands. The app and auth verifier share the temporary key without writing it to the checkout. Omit `PORT` to allow Vite to pick a free port. An explicit `PORT` must be available. `RELAY_URL` takes precedence over `RELAY_PORT` in the app.

```bash
export PORT=1520 RELAY_PORT=5443 AUTH_PORT=5440
RELAY_SECRET="$(moq auth generate --out -)"
export RELAY_SECRET
```

## Commands

| Command | Description |
| --- | --- |
| `just hang-dev` | Run the Vite dev server (default port 1420) (with `/room/*` token routes) |
| `just hang-build` | Build the app (`bun run --cwd hang/app build`) |
| `just hang-deploy` | Escape hatch: build and deploy straight to `hang.live`, skipping the preview-URL smoke |
| `bun run --cwd hang/app check` | TypeScript typecheck |
| `bun run --cwd hang/app test` | Worker, dev middleware, and app tests, including Happy DOM component tests |
| `just hang-test-media` | Playwright Chromium end-to-end media tests |
| `just hang-smoke` | Two guests and a viewer exercise live media and room permissions on a private relay |
| `bun run --cwd hang/app smoke https://hang.live` | Two-page Playwright smoke test against a deployed origin |

The local Playwright recipes enter `nix develop .#smoke` automatically. Use that shell for a direct `bun` smoke against a deployed origin.

[Deploy Hang](../.github/workflows/deploy-hang.yml) publishes `hang.live` on pushes to `main` that change Hang, shared UI, root package files, the smoke helpers, or the workflow itself. It uploads a Worker version that takes no traffic, joins a room on that version's preview URL with the smoke above, and only then promotes it to 100%. A failed smoke leaves visitors on the previous version.

To roll back, promote an earlier version:

```bash
nix develop .#web --command wrangler versions list --cwd hang/app --env live
nix develop .#web --command wrangler versions deploy <version-id>@100% --cwd hang/app --env live --yes
```

## License

Dual-licensed under [Apache-2.0](../LICENSE-APACHE) or [MIT](../LICENSE-MIT), at your option.
