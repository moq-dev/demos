# [M] Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element

## Goal

`@moq/demo-voice` exposes a framework-free, DOM-free `VoiceSession` controller in `./embed` (driving published `@moq/publish` and `@moq/watch` directly via `@moq/signals` with zero hidden `<moq-watch>`/`<moq-publish>` DOM elements) and a single plain-DOM `<moq-voice>` custom element on `EmbedElement` + `@moq-demos/ui/dom` + `--_*` semantic theme tokens for both full and compact views—dropping `solid-js` 1.x, `@babel/core`, `babel-preset-solid`, and `vite-plugin-solid` completely from the package and workspace, fixing `CallLog`'s O(N) playhead scans, and removing the Solid JSX host-build caveat from `shared/ui/EMBED.md`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Full rewrite of `@moq/demo-voice`: extract headless `VoiceSession` on direct `@moq/publish` + `@moq/watch` APIs, replace `voice-demo.tsx` (868 LoC) + `element.tsx` + `stage.tsx` + `cat.tsx` + `transcript.tsx` with one plain-DOM `<moq-voice>` implementation, and remove Solid 1 + Babel from `voice/` completely (rejected: minimal `#29` rewrite of only the compact `<moq-voice>` embed while keeping Solid 1 `voice-demo.tsx` for `moq.dev`'s full page). Why: eliminates three hidden DOM elements, removes the `compact.hangup` unmount race hack, makes `./embed` genuinely headless like every other demo, removes hardcoded Tailwind colors in `full()`, and drops a second major `solid-js` version (`1.9.21` beside `hang/app`'s `2.0.6`) from `bun.lock`.

Implementation guidance:
- **Headless `VoiceSession` (`voice/src/session.ts`, exported from `voice/src/embed.ts`):**
  - Move the call state machine (`idle` | `checking` | `challenge` | `minting` | `dialing` | `live`), Turnstile token minting (`POST /voice/token`), status-broadcast monitoring (`Json.Snapshot.Consumer`), RTVI `transcript.json.z` stream pub/sub, `voice.json` `Timeline` ingestion, and `CallLog` wiring into a pure TypeScript class driven by `@moq/signals`.
  - Replace the three hidden `<moq-watch class="hidden">` / `<moq-publish class="hidden">` elements in `voice-demo.tsx:749-786` with direct `Watch.Broadcast` / `Watch.Player` (with `lookahead: 30s`, `delay: 100ms`) and `Publish.Broadcast` + `Publish.Source.Microphone`, so `stop()` / `close()` reliably flushes `session-ending` before tearing down connections—deleting the `compact.hangup` workaround.
  - Keep `Watch.Player`'s `origin` input cleanly injectable in `VoiceSession` so [`voice-network-freeze.md`](/quest/m2/voice-network-freeze.md) can insert its local `Moq.Origin.Producer` / `Moq.Broadcast.Producer` forwarding pump without restructuring `VoiceSession`.
- **Plain-DOM UI (`voice/src/element.ts`, `voice/src/stage.ts`, `voice/src/cat.ts`, `voice/src/transcript.ts`):**
  - Implement `<moq-voice>` on `EmbedElement` + `@moq-demos/ui/dom` + `@moq/signals`, keeping all existing attributes (`url`, `token-url`, `site-key`, `compact`, `paused`), Turnstile light-DOM `challenge` slot, lent `connection`, and `@moq/demo-voice/worker` contract intact.
  - Support both full (cat + buffer lead + transcript with packet underlines + legend) and compact (16:9 stage) layouts from one stylesheet built strictly on `--_*` aliases from `@moq-demos/ui/embed.css` (no hardcoded Tailwind `bg-slate-950` / `bg-green-500` classes, no inline `BufferLead` styles). **Preserve backwards-compatible default embedding**: either keep `<moq-voice>` defaulting to `compact` unless opted into full layout (e.g., `full` attribute or `layout="full"`, used by `voice/src/index.ts` for `moq.dev/voice`), or explicitly document any default change in `shared/ui/EMBED.md`'s Voice section so existing `<moq-voice url=...>` embeds in small cards do not silently expand into a full transcript.
  - Keep `voice/src/index.ts` working cleanly for `moq.dev/voice` and replace the Solid `./cat` export in `voice/package.json` with a framework-free plain-DOM `mountCat` / `<moq-cat>` helper (or drop `./cat` if `moq.dev` does not import it—verify downstream `moq.dev` before removing), while dropping `solid-js`, `@babel/core`, `babel-preset-solid`, and `vite-plugin-solid` from `voice/package.json`, `voice/vite.config.ts`, and `voice/tsconfig.json`.
- **`CallLog` & transcript performance (`voice/src/call.ts`):**
  - Replace the O(N) `for (const frame of this.reply)` scan on every `playhead()` update (`call.ts:381`) with a `#playedCursor` index that **rewinds whenever `received()` inserts a frame at or before `#playedCursor`** (so out-of-order stats arrivals behind the playhead are still marked `played` instead of stuck as `buffered`), add a dedicated regression test in `voice/src/call.test.ts`, avoid O(N) `this.publishes.filter(...)` per received frame (`call.ts:312`), and avoid recomputing full-transcript word alignment from scratch on every 100 ms tick.
- **Docs & tests:**
  - Update `shared/ui/EMBED.md`'s Voice bullets to remove the Solid 1 JSX / `vite-plugin-solid` host-build caveat and reflect the full vs. compact layout contract accurately.
  - Preserve and expand `voice/src/element.test.ts`, `voice/src/embed.test.ts`, `voice/src/call.test.ts`, and `voice/src/mouth.test.ts` (including a headless `VoiceSession` lifecycle + `session-ending` cleanup test and a large-call `CallLog` test), and verify `just ci` passes cleanly.

## Closes

- [moq-dev/demos#29](https://github.com/moq-dev/demos/issues/29)

## Related

- [Add simulated 3s network drop test to Voice AI](/quest/m2/voice-network-freeze.md) - plugs its local broadcast forwarding pump and 3s freeze control into the rewritten `VoiceSession`
- [Harden shared/ui EmbedElement and document submodule embed consumption](/quest/m2/shared-ui-embed-hardening.md) - shared `EmbedElement` contract and `EMBED.md` updates
