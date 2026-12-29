# [S] Enforce Hang worker/room boundaries in Biome and harden join, token, and CLI command contracts

## Goal

Restore the missing Biome boundary rules that `AGENTS.md` and `hang/app/AGENTS.md` already claim enforce `@moq/clock`, Worker isolation, and `protocol.ts` purity, and make Hang's room-join, token-signing, renewal, identity, and external CLI command contracts fail closed: reject invalid rooms and empty/wildcard participant paths inside exported `Room.join`, validate/normalize `Relay` bindings while preserving `RELAY_URL` base paths, add `Cache-Control: no-store` to token responses, validate `Grant`/`External` responses and `lifetime > 0` in `protocol.ts`/`api.ts`/`relay.ts`, make `Join.start()` self-aborting, eliminate the `"pending"` literal identity sentinel in `join.ts`/`local.ts`, and enforce `pasteable()` inside `Stream.ingest`/`egress`.

## Plan

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Restore scoped `overrides` (`noRestrictedImports` + `noRestrictedGlobals`) in root `biome.jsonc` enforcing the exact boundaries documented in `AGENTS.md:7` and `hang/app/AGENTS.md:3,6` (rejected: leaving those four boundaries as prose rules after the monorepo import dropped `hang.live`'s Biome overrides). Why: verified zero existing violations in `hang/app/src/room/`, `hang/app/worker/`, and `hang/app/src/protocol.ts`, so Biome turns all four prose rules into hard check failures immediately.
- ✅ Harden `Room.join`, `parseRelayEnv`, `protocol.ts`/`api.ts`/`relay.ts`, `Join`, `Local` identity gating, and `Stream.ingest`/`egress` while keeping wire compatibility with deployed tabs per `hang/app/AGENTS.md:6` (rejected: adding strict `Content-Type` rejection on `/room/:room/join` that could break staged-deploy or curl callers, or pushing identity-optional changes upstream to `@moq/room` before guarding locally). Why: eliminates real security/DoS/race footguns (accidental full-room `publish: [""]` tokens, 0ms infinite renewal DDoS loops, concurrent overlapping `Join.start()` loops, `"pending"` broadcast leaks, and forgotten `pasteable()` terminal escape injection) with zero breaking deploy skew.

Implementation guidance:
- **Biome boundary rules (`biome.jsonc`):**
  - Add scoped `overrides` enforcing:
    1. `hang/app/src/room/**/*.ts` (excluding `*.test.ts` if tests need `setSystemTime`/timers; verify `*.test.ts` first): `noRestrictedGlobals` forbidding `Date`, `performance`, `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval` (use `@moq/clock`) and `noRestrictedImports` forbidding `solid-js` and `@solidjs/*`.
    2. `hang/app/worker/**/*.ts`: `noRestrictedGlobals` forbidding browser DOM globals (`window`, `document`, `navigator`, `localStorage`, `sessionStorage`, `HTMLElement`) and `noRestrictedImports` forbidding `solid-js`, `@solidjs/*`, and `../src/*` paths other than `../src/protocol`.
    3. `hang/app/src/protocol.ts`: forbid browser DOM globals and imports from `../worker/*` or other app modules.
    4. `hang/app/src/**/*.{ts,tsx}` (excluding `*.test.*`): forbid importing `../worker/*` (only `dev/room-tokens.ts` and tests import `worker/`).
  - Run `bunx biome check .` to verify zero false positives across the repo.
- **Worker fail-closed signing & env validation (`hang/app/worker/room.ts`):**
  - Add `parseRelayEnv(env: Relay)` validating non-empty `RELAY_URL` (http/https), normalized `RELAY_PREFIX` (via `Moq.Path.from` / rejecting leading, trailing, or duplicate slashes and dot segments), and valid `RELAY_SECRET` JWK; build the room URL by appending `/${prefix}/${room}` onto `RELAY_URL`'s existing pathname (preserving any base path instead of `new URL("hang/room", base)` silently discarding `/v1`). Return HTTP 503 plain text if Worker bindings are misconfigured instead of an unhandled 500.
  - Inside exported `Room.join(env, room, path)`, validate `Protocol.isValidRoom(room)` AND validate `path` is a non-empty participant identity (`Protocol.isParticipantPath(path)`: two segments `(guest|external)/<id>` where `<id>` matches `^[A-Za-z0-9._-]+$` and is neither `.` nor `..`, rejecting `""`, dot segments, and wildcards) so no direct caller can accidentally mint a full-room `publish: [""]` (`["**"]`) or cross-room grant.
  - Add `headers: { "Cache-Control": "no-store" }` to both `POST /room/:room/join` and `POST /room/:room/external` JSON responses (matching `voice/worker/voice.ts` and `sites/lib/worker.ts`).
- **Typed `protocol.ts`, `api.ts`, and `relay.ts` (`hang/app/src/`):**
  - Add branded `RoomName` + `parseRoomName(value)` and runtime validators `parseGrant(raw)` & `parseExternal(raw)` in `hang/app/src/protocol.ts` (validating HTTP(S) `relay` URL, non-empty valid `path`, non-empty token strings, and finite `lifetime > 0`).
  - Have `Api.join(room, signal)` and `Api.external(room)` validate `room` via `parseRoomName` (and `encodeURIComponent`) before calling `fetch`, and validate responses with `parseGrant` / `parseExternal` instead of blindly casting `response.json()`.
  - Guard `Relay.renew` (`hang/app/src/relay.ts:41`): throw immediately if `grant.lifetime !== undefined && !(Number.isFinite(grant.lifetime) && grant.lifetime > 0)` so a zero/negative/NaN lifetime can never spin an infinite 0ms renewal loop against the Worker.
- **Self-aborting `Join` & eliminating `"pending"` sentinel (`hang/app/src/join.ts`, `hang/app/src/room/local.ts`, `hang/app/src/sup.tsx`):**
  - Have `Join` own `#attempt?: AbortController`: every `start(sign, signal?)` aborts the prior `#attempt` automatically (linking an optional caller `signal` via `AbortSignal.any`), and add `close()` to abort and clear state—eliminating the prose rule *"Abort the previous attempt's signal first"* (`join.ts:45`) and making concurrent overlapping renewal loops unrepresentable.
  - Replace the duplicated `"pending"` literal path sentinel (`join.ts:38`, `local.ts:41`) with `identity: Signal<Moq.Path.Valid | undefined>` initialized to `undefined`: `Local` keeps `this.core.enabled` gated by `(roomEnabled && identity !== undefined)` (passing a safe placeholder only to `@moq/room` while `core.enabled` is guaranteed `false`), making publishing under `"pending"` unrepresentable before a grant or across rejoins.
- **Fail-closed CLI command generation (`hang/app/src/stream.ts`):**
  - Call `pasteable(...)` inside `moq()` / `ingest()` / `egress()` for `relay`, `token`, and `broadcast` (throwing an explicit `Error` on any ASCII/C1 control character) so no caller can emit a terminal-escape-injected command by forgetting to pre-check `pasteable()`.
- **Tests:**
  - Add/update tests in `hang/app/worker/room.test.ts`, `hang/app/src/api.test.ts`, `hang/app/src/relay.test.ts`, `hang/app/src/join.test.ts`, `hang/app/src/room/local.test.ts`, and `hang/app/src/stream.test.ts` covering every invariant above, plus `bunx biome check .` and `just ci`.

## Related

- [Parallelize just ci checks and builds and avoid redundant pre-push reruns](/quest/m2/parallel-ci-and-smart-pre-push.md) - wires `bunx biome check .` into `just check-js`
- [Bound untrusted Hang peer metadata and prevent Space.add leak on duplicate id](/quest/m2/hang/peer-metadata-bounds.md) - parallel companion quest hardening Hang's peer-to-peer metadata and spatial canvas boundary
- [Cap external publishers' bitrate in hang.live](/quest/m2/hang/external-rate-cap.md) - touches `hang/app/worker/room.ts` `external()` independently
