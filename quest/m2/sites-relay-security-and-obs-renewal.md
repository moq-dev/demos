# [S] Fix Sites relay URL/JWT leak, Worker OBS headers, and OBS renewal races

## Goal

Unify broadcast and relay URL parsing in `sites/lib/broadcast.ts` so invalid `?relay=` fails closed without leaking `?jwt=` and dot/slash segments cannot traverse relay prefixes, enforce `Referrer-Policy: no-referrer` and HTTP method correctness across all Worker asset/OBS paths, fix the try-token renewal and teardown races in `sites/watch/src/obs.ts`, and expand the fuzz and DOM tests to prove every boundary.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Consolidate the duplicated relay/broadcast parser from `sites/watch/src/obs-config.ts` into `sites/lib/broadcast.ts` with fail-closed semantics (rejected: keeping two divergent parsers where `broadcast.ts` silently falls back to `cdn.kixel.ai` and forwards `?jwt=` on invalid `?relay=`).
- ✅ Keep this quest focused on security/correctness bugs in `sites/lib/` and OBS try-token renewal/teardown in `sites/watch/src/obs.ts` that remain even after `/quest/m2/sites-shrink-obs-recovery.md` lands (rejected: deferring JWT-leak, path-traversal, and renewal-race fixes behind upstream `moq-dev/moq#15021`).

Implementation guidance:
- **Broadcast, relay, redirect & share boundaries (`sites/lib/{broadcast,route,share}.ts`, `sites/watch/src/obs-config.ts`):**
  - Fail closed (`return undefined`) in `Broadcast.relay()` (`broadcast.ts:69-78,93-109`) when `?relay=` is present but invalid (never fall back to `fallback` and attach `?jwt=`), reject userinfo, query, and fragment on `?relay=`, and share the parser/constants (`CLOUDFLARE_RELAY_DOMAIN`, `DNS_LABEL`) with `obs-config.ts`.
  - Reject decoded `.`, `..`, and `/`-containing segments in `Broadcast.parse()` (`broadcast.ts:24-41`, keeping empty segments ignored as today so trailing/doubled slashes like `/demo/bbb.hang/` continue working) and validate `route.ts` `redirect()` (`route.ts:4-14`, ensuring every redirect target parses as a valid `Broadcast`), and `encodeURIComponent(broadcast.project)` in `Broadcast.relay()` (`broadcast.ts:75`).
  - Validate `/try/*` broadcast names in `Share.url()` (`sites/lib/share.ts:11-14`) against `Try`'s Crockford 10-char `.hang` rule before rendering share links/QR codes.
- **Worker & dev server (`sites/lib/{worker,dev}.ts`, `sites/watch/wrangler.jsonc`, `sites/.env.*`):**
  - Add `/obs`, `/obs.html`, and `/index.html` to `run_worker_first` (or route them through the Worker) in `sites/watch/wrangler.jsonc:19`, and apply `Referrer-Policy: no-referrer` to matched asset responses when `isObs(url)` is true (`sites/lib/worker.ts:44-56`).
  - Reject non-`GET`/`HEAD` methods (returning `405` with `Allow: GET, HEAD`) or preserve `request.method` in the SPA fallback (`worker.ts:50-51`) so `HEAD` returns no body and `POST`/`DELETE` do not return 200 HTML; share the redirect + OBS header helper between `worker.ts` and `dev.ts`.
  - Prune dead `PUBLIC_VOICE_*` vars from `sites/.env.{live,development}` / `sites/env.d.ts` and stale Astro comments in `sites/{pub,watch}/{vite.config.ts,wrangler.jsonc}`.
- **OBS try-token renewal & teardown (`sites/watch/src/obs.ts:144-201,345-383`):**
  - Coalesce a reactive `SessionCode.Expired` `renew(true)` arriving while proactive `renew(false)` is in flight (`renewing = true`): immediately set `enabled.set(false)` when coalescing so that `enabled.set(true)` on completion actually drives an off→on connection restart, and assert that off→on transition in `obs-dom.isolated.test.ts`.
  - Pass `{ signal }` to `Watch.Clock.sleep` in backoff (`obs.ts:193-201`), handle expiry crossing during backoff instead of silently abandoning renewal, allow cancelling startup `mint()` on `pagehide`/teardown with an operator message (`obs.ts:144-149`), and call `view.removeEventListener("pagehide", pagehide)` when the programmatic disposer runs (`obs.ts:378-383`).
- **Mechanical proofs:**
  - Expand `sites/lib/broadcast.test.ts` (parse, path, malformed escapes, `%2e%2e`/`%2f` traversal, invalid `?relay=` + `?jwt=`), `sites/lib/worker.fuzz.isolated.test.ts` (generate `/obs`, `/obs.html`, `/index.html`, `HEAD`/`POST`, assert `Broadcast.parse(Location)` on every redirect), `sites/watch/src/obs-config.test.ts` & `obs-config.fuzz.test.ts` (non-vacuous `sanitize` test + path-prefix `%2e%2e` traversal), and `sites/watch/src/obs-dom.isolated.test.ts` (overlapping proactive/reactive renewal, backoff expiry, teardown listener cleanup); add isolated DOM tests for `sites/{pub,watch}/src/main.ts` core flows.

Verification when executing:
- Run `just ci` and `just sites-smoke`.

## Related

- [Shrink moq.watch OBS recovery loops onto upstream @moq/watch and @moq/net primitives](/quest/m2/sites-shrink-obs-recovery.md) - upstream-gated cleanup of `obs.ts` recovery loops; retains try-token renewal and teardown
