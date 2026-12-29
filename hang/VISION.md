# Vision

Hang is a personal vendetta against WebRTC disguised as a weird, fun video call.

WebRTC is great at Google Meet and miserable off the happy path—which is why every video call is the same rigid grid. Hang proves browser conferencing works on [Media over QUIC](https://moq.dev) (WebTransport, WebCodecs, WebAudio, WebGL) with **zero WebRTC**: cameras, mics, screen shares, chat, cursors, and wobbling tiles all ride on one protocol.

## What Hang Is For

Hang started with product ambitions and burned them down on purpose. There is **zero intent to build a SaaS product**. It has two jobs:

1. **Make MoQ undeniable in five seconds.** Open a link and a second tab (or invite a friend) to see and hear what one pull-based protocol for media, data, and interop beats WebRTC + SFUs + HLS on.
2. **Dogfood `moq-dev/moq` until building on it feels effortless.** Success means an outsider can read Hang's source and build their own app without copying hundreds of lines of media, room, or telemetry plumbing. Ugly glue or internal-API workarounds are bugs in `@moq/*`—fix them upstream and delete Hang's copy.

## Bets Worth Defending

- **Stateless full-featured conferencing, zero login.** Keep `/@room` anonymous and friction-free (one stateless Worker signing short-lived tokens, per-tab guest identity, no accounts/OAuth/D1/R2), while providing the essentials needed to hand a link to a coworker: a fast pre-join device preview, grid/speaker and spatial layout modes, screen sharing, and on-demand live captions from `kixel.ai`.
- **Break out of the boring grid.** Keep the WebGL2 scene, wobbling tiles, spatial audio, datagram cursors, and moving each other's tiles as the signature default. Owning the render loop instead of hiding behind `<video>` is the point.
- **Solo-testable in five seconds.** Let an anonymous visitor drop a live public MoQ test tile into their room so they can drag it, hear spatial panning, trigger `sd → hd` simulcast, and open **Inspect MoQ** before inviting anyone else.
- **Open interop, no gateways.** A room is a signed prefix on `cdn.kixel.ai`. Browsers, OBS, FFmpeg, GStreamer, and `moq` CLI publish as tiles or record any participant to MP4—no custom SFU.
- **Pull-based and on-demand.** Nothing streams until subscribed: zooming pulls HD simulcast, and captions (then translation) come from `kixel.ai` only while CC is on.
- **Legible transport.** **Inspect MoQ** shows `QUIC`/`WS`, simulcast shifts (`sd → hd`), tracks, and health grades—with generic grading and stats moving upstream into `@moq/watch`.

## Anti-Goals

- **SaaS product sprawl:** No accounts, OAuth, D1/R2, favorites, native/Tauri apps, self-hosted relays, E2EE, local in-browser AI speech (Whisper/TTS), memes, markdown chat, or chimes. (Automated zero-human preview-URL smoke deploys and instant rollback are encouraged; manual release ceremony is not.)
- **Public rooms on `/`:** Keep `/` a clean start/join page—never drop strangers into an unmoderated live room.
- **Local `@moq/*` shims:** Never copy what belongs in `moq-dev/moq` or depend on unexported internals; shrink Hang by upstreaming and consuming published `@moq/*` packages.
- **Defensive UI clutter and clever state machines:** Prefer deleting code (upstreaming to `@moq/*`) over manual knob clutter (latency dials, rendition pickers, JSON diagnostic dumps, wall-clock latency guesswork, unprofiled GPU/ABR toggles). Bold MoQ-native capabilities that showcase what WebRTC cannot do—such as massive read-only `?watch` town-hall fan-out on the same room prefix or on-demand `kixel.ai` captions/translation—are fair game when built cleanly on published `@moq/*` primitives.
