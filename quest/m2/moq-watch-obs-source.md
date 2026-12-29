# [S] Add transparent, control-free OBS Browser Source mode to moq.watch

## Goal

Let streamers paste or drag a `moq.watch` broadcast URL with `?obs` into a stock OBS Studio Browser Source (zero plugin install) so a guest's MoQ broadcast (such as a phone streaming via `moq.pub`) renders transparently at native size with full-gain unmuted audio, `visible="always"`, fragment-based `#jwt=` authentication, and setup-only error messages—verified by offline unit and DOM tests in `just ci`.

## Plan

Imported from [moq-dev/demos#39](https://github.com/moq-dev/demos/issues/39) (`moq-dev/obs#211` proved stock OBS Studio 32.2.2 CEF 127 achieves ~155 ms 1080p60 hardware-decoded playback over the previous production relay with zero plugin install).

Decided 2026-12-29 (agent, `/quest-plan` autonomous long-term direction):
- ✅ Implement OBS Browser Source mode as a `?obs` query flag on `moq.watch`'s canonical `/<project>/<name>` URLs (`sites/watch/` + `sites/lib/`) rather than a `/obs/<project>/<name>` path prefix or hosting in `moq-studio` (rejected: `/obs/...` path prefix, which collides with a tenant project named `obs` in `Broadcast.parse` and duplicates routing; hosting in `moq-studio`, which splits `moq.pub` → `moq.watch` links across domains). Why: matches `sites/lib/broadcast.ts`'s rule ("everything that isn't part of the broadcast's identity stays in the query"), lets any `moq.pub` `/try/<id>.hang` share link become an instant OBS Browser Source by appending `?obs`, and coexists naturally with OBS drag-and-drop query hints (`layer-name`, `layer-width`, `layer-height`).
- ✅ Accept `#jwt=<token>` in the URL fragment across `moq.watch` (taking precedence over `?jwt=`, merged into parameters before `Try.watch` and `Broadcast.relay`) so watch tokens never reach the `moq.watch` server or access logs while preserving backwards compatibility with existing `?jwt=` links.

Implementation guidance:
- **URL, fragment auth & OBS hint parsing (`sites/lib/broadcast.ts`, `sites/watch/src/obs.ts`):**
  - Parse `?obs` as enabled whenever the `obs` query parameter is present and not `"0"` / `"false"`.
  - Parse `jwt` from `location.hash` (supporting `#jwt=<token>` and `#...&jwt=<token>` via `URLSearchParams(hash.slice(1))`) and pass it into `Try.watch` / `Broadcast.relay` without rewriting the fragment into the query string or leaking it in requests to `moq.watch`.
  - Allow OBS drag-and-drop query parameters (`layer-name`, `layer-width`, `layer-height`) alongside `?obs`, `?relay=`, and `?cloudflare=` without interfering with broadcast resolution or `Try.watch`.
- **Zero-flash transparent OBS surface (`sites/watch/index.html`, `sites/watch/src/main.ts`):**
  - Run a tiny inline pre-paint script in `sites/watch/index.html` `<head>` that adds an `obs` class on `document.documentElement` whenever `?obs` is active so `html.obs, html.obs body` uses `background: transparent` from frame 0 (never flashing `#0f172a` inside an OBS scene).
  - In `?obs` mode, skip `Message.loading(...)` and omit `<moq-watch-ui>` completely: mount a bare `<moq-watch visible="always" volume="1">` filling `100% × 100%` of the viewport (no `max-width: 1280px`, no `aspect-ratio` cap, `canvas { width: 100%; height: 100%; object-fit: contain }`), with `muted` unset and explicit `volume="1"` (since `@moq/watch@0.22.1` defaults `volume` to `0.5` / -6 dB and `?obs` omits `<moq-watch-ui>`'s volume slider) so OBS's "Control audio via OBS" receives full-gain audio.
  - Hide the `<canvas>` element with CSS (`display: none` or `visibility: hidden`) until video is active and hide it again whenever the broadcast goes offline—do **not** rely on clearing the canvas, because `@moq/watch@0.22.1`'s Canvas2D renderer paints opaque `#000` on every draw even with no frame.
  - Show compact, legible on-page error text **only** for setup/configuration errors before the first frame (missing/invalid broadcast path, invalid/conflicting `?relay`/`?cloudflare`, refused token / `Try.watch` failure)—never loading indicators, brand logos, or buttons. Once playback has started (or on mid-stream relay/connection drops), stay transparent and log runtime errors to `console.error` so transient drops are never composited over the streamer's live program output.
- **Documentation & tests:**
  - Document `?obs`, `#jwt=<token>`, and OBS drag-and-drop hints (`layer-name`, `layer-width`, `layer-height`) briefly in `sites/README.md` (and note the manual OBS preview drag-and-drop check in PR validation when testing on a desktop with OBS).
  - Add offline unit/DOM tests in `sites/` covering `?obs` parsing (`?obs`, `?obs=1`, `?obs=0`, `?obs=false`), `#jwt=` fragment extraction and precedence over `?jwt=` (ensuring `Try.watch` respects a fragment token), OBS `layer-*` query tolerance, bare `<moq-watch visible="always" volume="1">` mounting without `<moq-watch-ui>` or loading chrome (asserting `volume === 1` and `muted === false`), CSS canvas hiding when offline, pre-first-frame setup error display, and post-first-frame runtime disconnect staying transparent (no error overlay). Run `just ci`.

## Closes

- [#39](https://github.com/moq-dev/demos/issues/39)
