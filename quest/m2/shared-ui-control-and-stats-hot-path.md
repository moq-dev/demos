# [S] Eliminate ControlPublisher timer churn, Stats HUD reflows, Gallery idle sockets, and try-token hangs

## Goal

Remove hot-path timer/layout thrash in `@moq/demo-ui` (`ControlPublisher`, `graph.ts`, `NetworkStatsHud`), stop `demo.moq.dev` from holding an open QUIC/WebTransport socket while hidden or paused (and parallelize its custom-element dynamic imports), and add bounded fetch timeout, retry, and token renewal to `sites/lib/try.ts` (`moq.pub` and `moq.watch`).

## Plan

Physical budget & baseline:
- **`ControlPublisher` (`shared/ui/src/control.ts:79-82, 127`):** Every `send()` bumps `#activity`, tearing down the prior `Effect`, calling `clearTimeout`, allocating a new `Effect`, and registering a fresh `30 s` `setTimeout` (`up to 1,800` timer allocs+cancels per `30 s` window at `60 Hz` input). Target: **1 timer wake per `30 s` idle window** (`1,800×` fewer timer mutations).
- **`graph.ts` & `NetworkStatsHud` (`shared/ui/src/graph.ts:53-139`, `stats.ts:165-184, 229-250`):** At `4 Hz` open HUD, 3 sparklines each write `value.textContent` and immediately call `getBoundingClientRect()` + `getComputedStyle(canvas).color` (**12 forced synchronous layouts/s** + **12 `getComputedStyle`/s**), shift arrays O(N), allocate nested `[x, y]` runs + `createLinearGradient` every draw; `NetworkStatsHud` calls `#label.replaceChildren(..., create("b", ...))` every tick and double-draws (`8 Hz`) when `link.sample` is unset. Target: **0 forced layouts/s**, **0 per-draw allocations** (`Float64Array(120)` ring), persistent DOM text nodes, coalesced `read()`/`draw()`, and **1 shared `getComputedStyle` read per tick** across the 3 graphs (preserving live host theme changes while caching size and gradient).
- **`gallery/` (`gallery/src/main.ts:1-2, 14-22`, `render.ts:68`):** `new Moq.Connection({ url })` has no `enabled` signal and stays connected permanently when the tab is hidden, `pagehide`d, or featured demo is paused (`saveData`/`prefers-reduced-motion`); `for ... await load()` serializes dynamic imports (`<moq-watch-support>` waits behind `<moq-fleet>`/`<moq-boy>`); `404.html` loads `@moq/net` and `@moq/watch`. Target: **0 active sockets** when hidden/bfcached, parallel `Promise.all` custom-element imports, no `@moq/net` on `404.html`/non-live pages.
- **`sites/lib/try.ts` (`try.ts:28-36`, `sites/pub/src/main.ts:29-42`, `sites/watch/src/main.ts:34-39`):** Unbounded `fetch()` hangs until OS TCP timeout when callers omit `signal`; `moq.pub` and `moq.watch` never retry `Try.Unavailable`, and `moq.watch` never renews expiring try tokens on reconnect (`Try.publish` mints a brand-new broadcast name per call, so `moq.pub` renewal is out of scope without a same-broadcast renewal endpoint). Target: bounded `10 s` fetch timeout (`timeoutSignal`), bounded `Unavailable` retry for `moq.pub`/`moq.watch`, and pre-expiry try-token renewal for `moq.watch`.

Implementation guidance:
- **Correctness fixes first (`shared/ui/src/{stats,graph,gamepad}.ts`, `boy/web/src/ui/styles/compact.css`, `gallery/`):**
  - In `shared/ui/src/stats.ts`: distinguish `"connecting"` from `"disconnected"` (`stats.ts:146-152`) so Voice call start shows `"Connecting…"` without flashing `"Offline"` or closing an open HUD; gate `Escape` interception (`stats.ts:132-141`) on `this.#open.peek()` so the closed pill does not swallow MoQ Boy's collapse shortcut; clear cached `stats` fallback when `link.sample.peek()` becomes defined (`stats.ts:223-234`); parameterize audio row labels instead of hardcoding `"Caller audio"`/`"Agent audio"` (`stats.ts:276-277`).
  - In `shared/ui/src/graph.ts`: guard `rgb(from ${resolved} r g b / 0.33)` (`graph.ts:100-101`) with a safe fallback when `addColorStop` throws `SyntaxError` on browsers lacking CSS Color 5 relative color syntax, and close single-point fill polygons to `(left - 1, h)` (`graph.ts:108-115`).
  - In `boy/web/src/ui/styles/compact.css:204-207`: respect `@layer network-stats` focus ring styling (`shared/ui/EMBED.md:121`).
  - In `shared/ui/src/gamepad.ts`: skip `onPoll([])` on `focus`/`focusin`/`visibilitychange` when `!wasPolling && !pads.length` (`gamepad.ts:51-56`), guard `within.isConnected` before reading `getRootNode().activeElement` (`gamepad.ts:43`), and add `ShadowRoot` coverage to `shared/ui/src/gamepad.isolated.test.ts`.
  - In `gallery/`: add `gallery/public/_headers` (CSP + MIME/security headers), smoke `/assets/` worklet/WASM headers plus rendered `<moq-fleet>` state and featured-demo unpause in `gallery/smoke.ts`, and decouple element loading in `gallery/src/main.ts:10-23` so featured and auxiliary custom elements can coexist.
- In `shared/ui/src/control.ts`: store `#lastActivity = now()` (or `undefined` when `held`) on `send()` and drive idle expiry with a single timer that checks `remaining = idle - now().since(#lastActivity)` on wake and reschedules only if `remaining > 0`. Add deterministic `@moq/clock` tests asserting zero timer recreation per `send()`.
- In `shared/ui/src/graph.ts` & `stats.ts`: cache `(width, height)` standalone in `graph.ts`'s `ResizeObserver` from `ResizeObserverEntry` (falling back to `getBoundingClientRect()` only before first observation, updating on `0 × 0` hidden/detached transitions, and skipping unchanged `value.textContent` writes) so direct `graph()` callers like Hang's `Debug`/`NetworkDebug` (`hang/app/src/room/debug.ts:457-459, 573`) also get zero `getBoundingClientRect` in `draw()`; read `getComputedStyle` once per tick shared across the 3 graphs (so live host theme class toggles still update sparkline colors immediately) and cache the `CanvasGradient` invalidated only on color or height change; replace `samples` + `runs` allocations with a fixed `Float64Array(120)` ring and single-pass min/max; keep persistent `Text`/`<b>` nodes in `#label` skipping unchanged writes; coalesce async `read()` and `draw()`; verify the `@moq/demo-ui` version in `shared/ui/package.json` against `origin/release` (`shared/release.ts:134-182`; already bumped to `0.3.0` by `#220`).
- In `gallery/src/main.ts` & `render.ts`: wire `enabled` driven by `!document.hidden` + `pagehide`/`pageshow` (and live-badge/featured demand) into `new Moq.Connection(...)`; replace sequential `for ... await load()` with `Promise.all(...)`; omit `/src/main.ts` on `404.html` and lazy-import `@moq/net` + `./live.ts` only when needed.
- In `sites/lib/try.ts`, `sites/pub/src/main.ts`, and `sites/watch/src/main.ts`: compose `timeoutSignal(Duration.secs(10), { signal })` inside `request()`, add bounded retry for `Try.Unavailable`, and wire pre-expiry try-token renewal for `moq.watch` only (leaving `moq.pub` without renewal unless a same-broadcast renewal endpoint is added upstream).
- **Measurement & hillclimb gate:** Verify forced layout count (`0` in `graph.ts`), `ControlPublisher` timer-count test (`1` vs `1,800`), gallery hidden-tab socket close, and `gallery` page load waterfall before and after. Keep only measured gains.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just sites-smoke`, and `just gallery-smoke`.

## Closes

- [#226](https://github.com/moq-dev/demos/issues/226)

## Related

- [Shrink moq.watch OBS recovery loops onto upstream @moq/watch and @moq/net primitives](/quest/m2/sites-shrink-obs-recovery.md) - replaces `obs.ts` separately once `@moq/*` `0.23` ships
