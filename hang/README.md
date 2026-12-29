# Hang

Real-time spatial conferencing built on [Media over QUIC](https://moq.dev) with zero WebRTC. Try it at [hang.live](https://hang.live).

See [`VISION.md`](VISION.md) for product goals and anti-goals.

## Structure

```text
├── app/
│   ├── src/      # SolidJS + Vite + Tailwind CSS v4 frontend and WebGL2 room renderer (@hang/live)
│   ├── worker/   # Stateless Cloudflare Worker signing /room/:room/join and /room/:room/external
│   └── dev/      # Vite middleware running the Worker's room-token routes in local dev
├── dev/          # Local moq-relay config (root.toml) and auth helper recipes
└── scripts/      # Release/check helper scripts
```

Media streams over WebTransport via published `@moq/*` packages from npm, through [cdn.moq.dev](https://cdn.moq.dev) in production and a local `moq-relay` in development.

## Local development

From the repository root (inside `nix develop` or via `direnv`):

```bash
just install
just hang-dev
```

`just hang-dev` starts the Vite dev server on port `1420` with local `/room/*` token signing middleware (`app/dev/room-tokens.ts`). By default (`app/wrangler.jsonc`), dev tokens target `http://localhost:4443` under prefix `demo` and sign with `hang/dev/root.jwk` (override via `RELAY_URL`, `RELAY_PREFIX`, and `RELAY_SECRET`).

To run a local relay and auth verifier alongside `just hang-dev` (requires `moq` and `moq-relay` on `PATH`):

```bash
just -f hang/dev/justfile auth-key   # generates hang/dev/root.jwk
just -f hang/dev/justfile root       # moq-relay on :4443 using hang/dev/root.toml
just -f hang/dev/justfile auth       # moq auth verifier on 127.0.0.1:4440
```

## Commands

| Command | Description |
| --- | --- |
| `just hang-dev` | Run the Vite dev server on port 1420 (with `/room/*` token routes) |
| `just hang-build` | Build the app (`bun run --cwd hang/app build`) |
| `just hang-deploy` | Build and deploy `@hang/live` to `hang.live` with the Nix-pinned Wrangler |
| `bun run --cwd hang/app check` | TypeScript typecheck |
| `bun run --cwd hang/app test` | Worker, dev middleware, and app tests, including Happy DOM component tests |
| `bun run --cwd hang/app test:media` | Playwright Chromium end-to-end media tests (requires `moq-relay` on `PATH`) |
| `bun run --cwd hang/app smoke https://hang.live` | Two-page Playwright smoke test against a deployed origin |

Run the Playwright commands in `nix develop .#smoke` for Chromium.

[Deploy Hang](../.github/workflows/deploy-hang.yml) publishes `hang.live` on pushes to `main` that change Hang, shared UI, root package files, or the workflow itself.

## License

Dual-licensed under [Apache-2.0](../LICENSE-APACHE) or [MIT](../LICENSE-MIT), at your option.
