# MoQ Boy

Crowd-controlled Game Boy Color and NES emulators streamed over [Media over QUIC](https://moq.dev). Try it at [moq.dev/boy](https://moq.dev/boy).

```text
├── rs/    # Rust: moq-boy emulator producer (boytacean + tetanes-core)
└── web/   # Web: <moq-boy> element (@moq/demo-boy) and rom.moq.dev R2 Worker
```

Viewers watch the stream with sub-second latency and collectively hold buttons on shared controllers (union semantics, "anarchy mode"). Each emulator auto-pauses when nobody is watching and preserves game state across pauses. Pausing releases all buttons and clears pending votes.

## Consoles

The ROM's file extension selects the console:

| Extension | Console | Resolution | Controllers |
| --- | --- | --- | --- |
| `.gb`, `.gbc` | Game Boy Color | 160×144 | 1 |
| `.nes` | NES | 256×240 | 2 by default (1–4 via `--controllers`) |

With multiple controllers, viewers pick which controller to play. Every active player must vote within 30 seconds to reset the game. A viewer can vote before pressing any buttons. Each extra anonymous viewer adds one required vote, so opening more connections cannot override another player. One player can also block a reset until they leave. With a single controller, anyone can reset. After a viewer reset, the game ignores reset requests for 30 seconds, even across pauses.

## Running locally

With a MoQ relay listening on `http://localhost:4443`:

```bash
just install
just boy-start path/to/game.gbc                     # run emulator against local relay
just boy-web                                        # in another terminal
just boy-start path/to/game.nes https://relay.example.com/demo --controllers 2
```

`just boy-smoke` plays a generated test ROM through a private relay in headless Chromium.

For `moq-boy` CLI flags and build details, see [`rs/README.md`](rs/README.md).

## Broadcasts

By default (`--prefix boy`):

- **Game:** `{prefix}/game/{name}` (override with `--prefix-game`) — H.264 video, Opus audio, and a `status` JSON snapshot track.
- **Viewer:** `{prefix}/viewer/{name}/{viewer}` (override with `--prefix-viewer`) — `command` JSON snapshot track published while a viewer is giving input (stops after 60 seconds idle).

Button snapshots can include a `seq` (u32) and `sent_ms` (nonnegative safe integer on the viewer’s monotonic clock). The emulator returns the last applied pair under `status.echoes[viewer]`. Both fields are optional. Older emulators ignore them and older viewers ignore the extra status field. Control RTT measures the round trip through the emulator, independently of media buffering.

## Controls

- **Keyboard:** Arrow keys or WASD (D-pad), `Z` (B), `X` (A), `Enter` (Start), `Shift` (Select).
- **Gamepad:** Standard Gamepad API controllers (D-pad or left stick, face buttons by position, Start/Select).

## Embed

Import `@moq/demo-boy/element` and mount `<moq-boy>`:

```html
<script type="module">
	import "@moq/demo-boy/element";
</script>
<moq-boy compact url="https://relay.example.com/demo"></moq-boy>
```

Extra attributes beside `url`, `compact`, and `paused`: `prefix` (default `boy`), `prefix-game`, and `prefix-viewer`. See [`../shared/ui/EMBED.md`](../shared/ui/EMBED.md) for the full embed and headless (`@moq/demo-boy/embed`) contract.

## ROM hosting (`rom.moq.dev`)

`web/src/worker.ts` and `web/wrangler.jsonc` define a read-only Cloudflare Worker that serves `.gb`, `.gbc`, and `.nes` ROMs from the `rom-moq-dev` R2 bucket. Deploy it with `just boy-deploy`.
