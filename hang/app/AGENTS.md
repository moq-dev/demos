The SolidJS frontend and Cloudflare Worker for `@hang/live` (`hang.live`), deployed together as one Worker version.

- `src/room/` holds the WebGL2 spatial room (`gl/`, physics, chat) on `@moq/signals` (bridged to Solid via `src/util/solid.ts`) and `@moq/clock`.
- `worker/room.ts` is a stateless `@moq/auth` signer for `POST /room/:room/join`, `/room/:room/watch`, and `/room/:room/external` (`RELAY_SECRET`, `RELAY_PREFIX`). Every token must stay scoped to its room. Participants can publish only beneath their own identity. Watch tokens grant no publishing.
- Keep `src/protocol.ts` and Worker routes backward-compatible with already-open tabs from the previous deploy (live deploys serve the new Worker behind cached/open pages).
- DOM and Solid JSX tests use `*.dom.test.ts{,x}` (`bun run --cwd hang/app test:app <path>` for one file). Run `just hang-test-media` and `just hang-smoke` for Chromium + local-relay E2E and deploy-skew checks.
