# Voice AI demo

Browser frontend (`<moq-voice>`, `@moq/demo-voice`) and `/voice/token` Cloudflare Worker for the Pipecat [Media over QUIC](https://moq.dev) voice agent. Live at [moq.dev/voice](https://moq.dev/voice).

```text
├── src/      # Headless VoiceSession, <moq-voice> element, call/timeline logic, cat stage, and transcript UI
├── worker/   # Cloudflare Worker minting Turnstile-gated, rate-limited per-call JWTs
└── public/   # Cat mouth SVG assets
```

## How a call works

1. The component follows the public `voice/status` broadcast on the voice relay project to check agent capacity (`active`, `max`, `busy`, `budget_exhausted`).
2. When a visitor starts a call, the page sends a Cloudflare Turnstile challenge as `application/json` to `POST /voice/token` on the page's origin (`@moq/demo-voice/worker`).
3. The Worker applies a per-IP (IPv6 `/64`) rate limit, verifies Turnstile on the request hostname, generates a 16-character session ID, and returns a 360-second JWT scoped strictly to:
   - **publish:** `viewer/voice/{id}.hang` (caller microphone + RTVI `transcript.json.z`)
   - **subscribe:** `voice/{id}.hang` (agent audio + RTVI `transcript.json.z`) and `voice/status`

## Exports

| Subpath | Purpose |
| --- | --- |
| `@moq/demo-voice/element` | Registers `<moq-voice>` (compact by default, `full` for the transcript) |
| `@moq/demo-voice/embed` | Headless `VoiceSession`, `CallLog`, `Timeline`, `align`, and the shared `./lib` contract |
| `@moq/demo-voice/cat` | `mountCat` and the animated `<moq-cat>` used on `moq.dev` |
| `@moq/demo-voice/lib` | Shared broadcast path helpers (`STATUS`, `SESSION_ID`, `caller`, `agent`, `sessionId`, `TOKEN_SECS`, `Ticket`, `Refusal`) |
| `@moq/demo-voice/worker` | `ticket(request, env)` Cloudflare Worker handler for `POST /voice/token` |
| `@moq/demo-voice` | Full-page element factory (`moq.dev/voice`), expecting worklets at `/assets/` |

Pass a borrowed `connection` or a relay project `url` and a Turnstile `siteKey` to the full-page factory. See the [Voice embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md#voice) for embedding `<moq-voice>`, using the controller, and Turnstile/CSP notes.

## Worker bindings (`VoiceEnv`)

| Binding | Description |
| --- | --- |
| `VOICE_PROJECT` | Relay project root for minted tokens |
| `VOICE_KEY` | Signing JWK secret on `VOICE_PROJECT` |
| `TURNSTILE_SECRET_KEY` | Cloudflare Turnstile secret key |
| `VOICE_TURNSTILE_HOSTNAMES` | Optional comma-separated exact hostnames for proxies or test keys |
| `VOICE_RATE_LIMIT` | Cloudflare rate-limiting binding (`limit({ key })`) |

## Development

```bash
just install
bun run --cwd voice dev      # local dev page; accepts ?full&url=&site-key=&token-url=
bun run --cwd voice check
bun run --cwd voice test
bun run --cwd voice build
just voice-smoke             # call a synthetic agent through a private relay in headless Chromium
```
