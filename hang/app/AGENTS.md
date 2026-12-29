The SolidJS frontend and Cloudflare Worker for `@hang/live` (`hang.live`), deployed together as one Worker version.

- `src/room/` holds the WebGL2 spatial room (`gl/`, physics, chat) on `@moq/signals` (bridged to Solid via `src/util/solid.ts`) and `@moq/clock` (`Manual` in tests). Biome enforces the import and clock/global boundaries across `src/`, `src/room/`, `src/protocol.ts`, and `worker/`.
- `src/room/{watch,metadata,health,debug}.ts` carry temporary `@moq/*` 0.22 workarounds tracked in `quest/m2/hang/`; do not layer new abstractions onto them—upstream missing APIs to `moq-dev/moq` and delete them once `0.23` publishes.
- `worker/room.ts` is a stateless `@moq/auth` signer for `POST /room/:room/join` and `/room/:room/external` (`RELAY_SECRET`, `RELAY_PREFIX`); every token must stay scoped to its room and let a participant publish only beneath its own identity.
- Keep `src/protocol.ts` and Worker routes backward-compatible with already-open tabs from the previous deploy (live deploys serve the new Worker behind cached/open pages).
- From repo root: `bun run --cwd hang/app test` runs Worker, dev middleware, unit (`*.test.ts`), isolated (`*.isolated.test.ts`), and Happy DOM/Solid (`*.dom.test.ts{,x}`) tests (`bun run --cwd hang/app test:app <path>` for one DOM file). Run `just hang-test-media` and `just hang-smoke` for Chromium + local-relay E2E and deploy-skew checks.
