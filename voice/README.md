# Voice AI demo

Browser frontend (`<moq-voice>`, `@moq/demo-voice`) and `/voice/token` Cloudflare Worker for the Pipecat [Media over QUIC](https://moq.dev) voice agent. Live at [moq.dev/voice](https://moq.dev/voice).

```text
├── src/      # SolidJS <moq-voice> element, call/timeline logic, cat stage, and transcript UI
├── worker/   # Cloudflare Worker minting Turnstile-gated, rate-limited per-call JWTs
└── public/   # Cat mouth SVG assets
```

## How a call works

1. The component follows the public `voice/status` broadcast on the voice relay project to check agent capacity (`active`, `max`, `busy`, `budget_exhausted`).
2. When a visitor starts a call, the page sends a Cloudflare Turnstile challenge as `application/json` to `POST /voice/token` on the page's origin (`@moq/demo-voice/worker`).
3. The Worker limits calls per IPv4 address or IPv6 `/64` and checks that Turnstile passed on an allowed hostname (by default, the request hostname). It returns a 16-character session ID and a 360-second JWT with these grants.
   - **publish:** `viewer/voice/{id}.hang` (caller microphone + RTVI `transcript.json.z`, capped together at 256,000 bits/s)
   - **subscribe:** `voice/{id}.hang` (agent audio + RTVI `transcript.json.z`) and `voice/status`

## Exports

| Subpath | Purpose |
| --- | --- |
| `@moq/demo-voice/element` | Registers `<moq-voice>` (Solid 1 JSX; always compact) |
| `@moq/demo-voice/embed` | Headless `CallLog`, `Timeline`, `align`, and all `./lib` exports |
| `@moq/demo-voice/cat` | Animated cat Solid component used on `moq.dev` |
| `@moq/demo-voice/lib` | Shared session, relay URL, ticket, refusal and status parsers, broadcast paths and track names |
| `@moq/demo-voice/worker` | `ticket(request, env)` Cloudflare Worker handler for `POST /voice/token` |
| `@moq/demo-voice` | Full-page Solid component (`moq.dev/voice`), expecting worklets at `/assets/` |

Use `sessionId()` to generate a `SessionId` or `parseSessionId(value)` to validate one before passing it to `caller()` or `agent()`. The relay URL must include the project path. A trailing slash is optional. Each call uses only its own JWT, discarding any query or fragment on the status URL.

See [`../shared/ui/EMBED.md#voice`](../shared/ui/EMBED.md#voice) for embedding `<moq-voice>`, Solid Vite setup, and Turnstile/CSP notes.

## Worker bindings (`VoiceEnv`)

| Binding | Description |
| --- | --- |
| `VOICE_PROJECT` | Relay project root for minted tokens |
| `VOICE_KEY` | Signing JWK secret on `VOICE_PROJECT` |
| `TURNSTILE_SECRET_KEY` | Cloudflare Turnstile secret key |
| `VOICE_TURNSTILE_HOSTNAMES` | Optional comma-separated list of exact widget hostnames for proxies or test keys. Replaces the request hostname check. Keep test hostnames out of production. |
| `VOICE_RATE_LIMIT` | Cloudflare rate-limiting binding (`limit({ key })`) |

## Development

```bash
just install
bun run --cwd voice dev      # local dev page; accepts ?url=&site-key=&token-url=
bun run --cwd voice check
bun run --cwd voice test
bun run --cwd voice build
```
