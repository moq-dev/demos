# [S] Fix Hang audio-meter sub-step churn and live datagram timer/Zod overhead

## Goal

Remove Hang's per-sub-step `AnalyserNode` polling, silent-tile 1024-zero RMS loops, layout-triggering mic `<Meter>` mutations, and per-datagram `setInterval`/`setTimeout` teardown + Zod `safeParse` churn—preserving existing per-rAF cursor/drag send cadence without artificial rate caps, preserving `Relay.renew`'s silent-sleep recovery, and measuring multi-player `AudioContext` cost to ground any upstream `@moq/watch` shared-`AudioContext` issue.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Eliminate the per-send `250 ms` `setInterval` teardown, receiver `1000 ms` `setTimeout` teardown, and hot-path Zod `safeParse` overhead in `metadata.ts` while keeping `Space.#stream`'s existing once-per-rAF signal-change cadence intact—rather than imposing an artificial 20–30 Hz rate-cap crutch or stacking a second coalescing layer on top of `Space.#stream` (rejected: hard-capping outbound datagrams to 20–30 Hz; redundant coalescing that can delay empty cursor-clear updates).
- ✅ Do not file an unmeasured upstream `moq-dev/moq` issue for shared `AudioContext` ahead of execution; measure multi-player `AudioContext` memory/thread/latency cost here first and file the upstream issue with concrete numbers plus ownership/suspension/sample-rate design only if warranted.

Physical budget & baseline:
- **Audio meter (`hang/app/src/room/broadcast.ts:235`, `audio.ts:59-75`, `controls/capture.tsx:127-146, 371, 386, 488-499`, `prejoin.tsx:34-44`):** `tile.audio.tick()` runs inside the fixed-timestep physics loop (`up to 4×` per stalled frame on identical samples); tiles with no `#analyser` still run `buffer.fill(0)` + a 1,024-iteration RMS loop every step and decay toward denormals for ~2,000 steps; local mic pushes `audio.level` at `60–240 Hz` through `solid()` into `<Meter>` mutating **layout-triggering `style.top`** inside the `"Toggle microphone"` button; `suspended()` guesses mic `AudioContext` state with a `1 s` timer; `Prejoin` runs an unconditional `60 fps` rAF meter during silence. Target: **≤1 `AnalyserNode` sample per visual frame**, **0 loops on silent/no-analyser tiles**, compositor-only `transform: scaleY()`, event-driven `AudioContext.state`, parked `Prejoin` meter on silence.
- **Live datagrams (`space.ts:509-537`, `metadata.ts:346-359, 535-575`):** Whenever live cursor/drag state changes on a frame, `serveLive()` runs `JSON.stringify` + `TextEncoder`, sends a datagram, AND destroys/recreates a `250 ms` `setInterval`; on receive, every incoming datagram runs `JSON.parse` + Zod `LiveSchema.safeParse` + destroys/recreates a `1000 ms` `setTimeout` (`600–1,200` timer cycles/s with 10 peers). Target: **0 `setInterval`/`setTimeout` teardowns per datagram** and **0 Zod allocations** on the hot path.
- **Cold timer/memory hygiene (`components/stream.tsx:23, 39-53, 321`, `controls/capture.tsx:35`, `room/index.ts:125` / `locator.ts:20`):** Replace raw `setTimeout`s with `Clock.sleep`/`Effect.timer`, evict expired entries from `stream.tsx`'s `minting` map, and consolidate `Locator`'s split 7s/8s close+fade constants. Keep `hang/app/src/relay.ts:9-11`'s `SLEEP_CHECK` untouched so silent host sleep without `online` events still renews tokens (`relay.test.ts:74`).

Implementation guidance:
- Move `tile.audio.tick()` out of `Broadcast.step()` into `#frame()` (or the decoupled audio-sampling timer from [`hang-webgl-upload-and-compositor-starvation.md`](/quest/m2/hang-webgl-upload-and-compositor-starvation.md)); short-circuit `!this.#analyser` (`if (this.volume < 0.001) { this.volume = 0; return; } this.volume *= 0.7; return;`).
- Quantize `audio.level` updates (e.g. 1% steps) and render `<Meter>` in `capture.tsx:488-499` with `transform: scaleY(level)` + `transform-origin: bottom` instead of `style.top`.
- Replace `capture.tsx:127-146`'s 1 s `suspended()` timer with `AudioContext.state` + `statechange`, and park `Prejoin`'s meter animation when silent.
- In `metadata.ts` (staying clear of `Json.Window.Decoder` and `origin.request` shims deleted by `drop-room-watch-shims.md`): keep one persistent `250 ms` heartbeat interval checking `lastSent` instead of destroying/recreating the interval per send, replace receiver `heard` signal + `1000 ms` timer teardown with a single deadline timestamp checked on expiry, and replace `LiveSchema.safeParse` on the hot path with a direct validator matching the exact schema.
- Measure multi-player `AudioContext` cost (`room/index.ts:32`) across 1 vs 8 remote peers; if significant, file a grounded upstream issue in `moq-dev/moq` specifying shared-`AudioContext` ownership, close/suspend lifecycle, and sample-rate handling.
- **Measurement & hillclimb gate:** Benchmark before/after live-datagram send/receive throughput + JS allocs and active-call main-thread CPU (with 10 synthetic peers). Keep only measured gains; revert any change without a measurable improvement.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`.

## Related

- [Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims](/quest/m2/hang/drop-room-watch-shims.md) - touches other sections of `hang/app/src/room/metadata.ts`
- [Coalesce Hang WebGL2 uploads, park idle rAF, and fix compositor starvation](/quest/m2/hang-webgl-upload-and-compositor-starvation.md) - sibling Hang render/compositor quest
- [moq-dev/demos#207](https://github.com/moq-dev/demos/issues/207) - `<Meter>` mutates layout-triggering `style.top` inside the `"Toggle microphone"` button while the mic is active (note: at `smoke.ts:162` the mic is still off, so the primary `#207` suspects are WebGL2/compositor starvation and DOM reflows)
