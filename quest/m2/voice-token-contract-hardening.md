# [S] Harden @moq/demo-voice worker, token, and client relay-project contract

## Goal

Make `@moq/demo-voice`'s shared contract (`voice/src/lib.ts`, exported via `./embed` and `./lib`) and Cloudflare Worker (`voice/worker/voice.ts`) fail closed before wasting user permissions, Turnstile solves, or rate-limit quota: brand and validate `SessionId` inside public `caller()`/`agent()`, share `normalizeProject`/`parseRelayProject`/`parseSameOriginUrl`/`parseTicket`/`parseRefusal`/`parseAgentStatus` between Worker and client so trailing slashes, missing project paths, cross-origin `token-url`s, and lent-URL query params cannot break calls late, require `Content-Type: application/json` and Turnstile `hostname` matching on `POST /voice/token`, fix IPv4-mapped IPv6 rate-limit collisions in `address()`, validate env bindings before touching rate limit/Turnstile, and cap voice publish token bitrate.

## Plan

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Validate `SessionId`, `VOICE_PROJECT`, `VOICE_KEY`, `VOICE_RATE_LIMIT`, `Content-Type: application/json`, Turnstile `hostname`, and publish bitrate cap in `voice/src/lib.ts` + `voice/worker/voice.ts`, and share the exact parsers with the client (rejected: keeping `parseTicket`/`refusal`/`parseAgentStatus` private in `voice-demo.tsx` and letting `relay.pathname.slice(1)` fail on trailing slashes or missing projects after mic + Turnstile + quota burn; leaving voice publish grants uncapped now that `cdn.moq.dev` enforces `@moq/auth` rate caps over QUIC and WebSocket). Why: turns six subtle security and embedder-configuration traps into fail-closed compile/setup checks without blocking or overlapping `voice-rewrite.md`.

Implementation guidance:
- **Shared typed contract (`voice/src/lib.ts`, re-exported from `voice/src/embed.ts`):**
  - Introduce branded `type SessionId = string & { readonly [brand]: "SessionId" }` with `parseSessionId(value: string): SessionId` (enforcing `SESSION_ID` `/^[a-z0-9]{16}$/`) and `sessionId(): SessionId`. Validate `id` inside `caller(id)` and `agent(id)` (throwing on malformed/wildcard input even from untyped JS callers).
  - Add `normalizeProject(value: string): string` (built on `Moq.Path.from`, rejecting empty, leading/trailing-slash-only, dot-segment, or wildcard project strings while trimming benign trailing slashes) and `parseRelayProject(url: URL): string` (extracting and validating the non-empty project path from a relay URL).
  - Add `parseSameOriginUrl(value: string, origin: string): URL` (rejecting invalid URLs and cross-origin `token-url`s up front, matching `EMBED.md:107`'s no-CORS contract).
  - Move `parseTicket(raw, expectedProject)`, `parseRefusal(raw)`, `parseAgentStatus(raw)`, `AgentStatus`, `RTVI_TRACK`, `TIMELINE_TRACK`, and `RTVI_VERSION` into `voice/src/lib.ts` (out of `voice-demo.tsx:194-231,337-340`) and export them from `voice/src/embed.ts` alongside `Refusal`.
  - Add `callRelayUrl(relay: URL, ticket: Ticket): URL` that constructs `${relay.origin}/${ticket.project}` with a clean query string containing only `?jwt=${ticket.token}` (stripping any stale query params or hash inherited from a host's lent `connection.url`).
- **Worker fail-closed hardening (`voice/worker/voice.ts`):**
  - Validate `VOICE_PROJECT` via `normalizeProject`, `VOICE_KEY` via `Auth.Key.parse` (caching or parsing before side effects), `TURNSTILE_SECRET_KEY`, and `typeof env.VOICE_RATE_LIMIT?.limit === "function"` **before** reading IP, consuming `VOICE_RATE_LIMIT`, or calling Turnstile—returning `503 unconfigured` (with a server-side `console.error` naming the missing/invalid binding) instead of burning quota and throwing an unhandled 500.
  - Require `Content-Type` media type `application/json` (parsing the media type before `;` case-insensitively so `application/json; charset=utf-8` passes, and returning `415 Unsupported Media Type` with `Cache-Control: no-store` otherwise) so cross-origin simple `POST` requests (`text/plain` / form posts) are blocked by browser CORS preflight before touching `VOICE_RATE_LIMIT`.
  - Fix `address(ip)` (`voice/worker/voice.ts:62-72`): unwrap IPv4-mapped IPv6 (`::ffff:a.b.c.d` and hex-form `::ffff:xxxx:xxxx`) to the IPv4 key instead of collapsing every IPv4-mapped caller into `0:0:0:0::/64` alongside `::1`, and reject malformed IPv6 strings (multiple `::`, >8 groups, invalid hex) with an explicit error instead of throwing `RangeError: Invalid array length`.
  - Require Turnstile `siteverify`'s `hostname` field to be a non-empty string matching `new URL(request.url).hostname` (or an explicit `VOICE_TURNSTILE_HOSTNAMES` allowlist in `VoiceEnv` for staging/proxied/test-key deploys), refusing missing or mismatched hostnames with `403 challenge` (updating `voice/worker/voice.test.ts`'s siteverify mock to include `hostname`).
  - Cap the minted caller publish grant bitrate (`publish: [{ path: Voice.caller(id), rate: Voice.PUBLISH_RATE_BPS }]` with `PUBLISH_RATE_BPS = 256_000`, giving >2.5x headroom for Opus voice + deflated RTVI JSON while preventing relay bandwidth abuse now that `cdn.moq.dev` enforces capped grants over both QUIC and WebSocket).
- **Client wiring (`voice/src/element.tsx` / `voice/src/voice-demo.tsx`, or `element.ts` / `session.ts` if `voice-rewrite.md` landed first):**
  - Validate `token-url` via `parseSameOriginUrl` (refusing invalid/cross-origin values via `refuse("token-url", true)` before rethrowing) and validate relay URLs have a non-empty project via `parseRelayProject` (failing closed before offering "Start talking" instead of crashing after mic + Turnstile + quota burn).
  - Switch ticket/refusal/status parsing and call URL construction to the shared `voice/src/lib.ts` helpers.
- **Tests:**
  - Add `voice/src/lib.test.ts` testing `SessionId` validation (`caller`/`agent` rejecting `"**"`, `"../x"`, `""`), `normalizeProject` (trailing slash, leading slash, empty), `parseRelayProject`, `parseSameOriginUrl`, `callRelayUrl` (stripping lent query params), and `parseTicket`/`parseRefusal`.
  - Expand `voice/worker/voice.test.ts` covering `415` non-JSON rejection before rate-limit, missing/invalid `VOICE_KEY`/`VOICE_PROJECT`/`VOICE_RATE_LIMIT` returning `503` without calling Turnstile, IPv4-mapped IPv6 `address()` distinct buckets + malformed IPv6 rejection, Turnstile `hostname` mismatch `403`, and the `256_000` bps publish rate claim on the signed JWT. Run `just ci`.

## Related

- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - parallel companion quest consuming these shared `voice/src/lib.ts` parsers inside headless `VoiceSession`
- [Make @moq-demos/ui EmbedElement fail-closed on lent connections, theme tokens, and attributes](/quest/m2/embed-fail-closed-contract.md) - companion embed-attribute refusal mechanism for `token-url` and `url`
- [Cap external publishers' bitrate in hang.live](/quest/m2/hang/external-rate-cap.md) - sibling `@moq/auth` publish bitrate cap on `cdn.moq.dev`
