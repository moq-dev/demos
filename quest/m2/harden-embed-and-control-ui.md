# [S] Harden EmbedElement, ControlPublisher, and shared/ui helpers

## Goal

Fix lifecycle, re-entry, disconnect cleanup, and error-path bugs in `@moq/demo-ui` (`shared/ui/src/embed.ts`, `control.ts`, `dom.ts`, `graph.ts`) and tighten `testEmbedContract` (`shared/test/embed-contract.ts`) plus unit tests so every embed package proves clean teardown, layout switching, and token-based rendering mechanically.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Make `LeaseClient.status()` track recently released viewer IDs in a bounded set and avoid reporting the client's own released route as `"spectator"` (rejected: keeping single-ID `#previous` and per-demo spectator workarounds in `fleet/web` and `stage/web`).
- ✅ Resolve CSS custom properties (`var(--_*)`) against the target canvas's computed style in `shared/ui/src/graph.ts` rather than forbidding CSS variables in sparkline callers (rejected: requiring callers to pass raw hex colors, which contradicts `shared/ui/EMBED.md` theme aliasing).

Implementation guidance:
- **`shared/ui/src/embed.ts` (`EmbedElement`):**
  - Empty `shadowRoot` (`root.replaceChildren(style)` or clear player children) on disconnect instead of returning early at `if (keep || !this.#attached) return;` (`embed.ts:295`), fulfilling the `Stage.root` contract (`embed.ts:61`).
  - Wrap `playing.stop()` (`embed.ts:291`) in `try/finally` so `this.#enabled.run(play && !this.#lent)` always runs even if a player throws during stop, and guard `#update()` against synchronous re-entry (e.g. rerun loop/dirty flag) so a re-entrant attribute/property write inside `stop()` cannot spawn a second overlapping player.
  - Fix `attributeChangedCallback` (`embed.ts:173-186`) so imperative `el.setAttribute("full", ""); el.setAttribute("compact", "")` on a detached `compact-default` element resolves to `compact = true`, while preserving the documented HTML upgrade precedence (`<moq-voice full compact>` resolves to `full` regardless of source attribute order, `embed.ts:183-184`), and test both cases side by side.
  - Skip rebuilding `<style>` and `.embed__play` (`embed.ts:297-315`) when `#update()` transitions from paused/idle to paused/idle with no visual change, preserving keyboard focus on `.embed__play`.
- **`shared/ui/src/control.ts` (`ControlPublisher` & `LeaseClient`):**
  - Fix `ControlPublisher.start()` (`control.ts:82-96`) error cleanup: only assign `this.#session` after `send()` and `route.announce()` succeed, or close `route` once without calling `producer.finish()` after `route.close()` and without firing `props.onStop` or recording `#previous` on a failed start.
  - Replace single-ID `#previous` in `LeaseClient` (`control.ts:183-199`) with a bounded set of recently released IDs and return `"free"` (or `"releasing"` / non-`"spectator"`) while the server status still echoes this client's own released ID; remove duplicate `#viewer` tracking workarounds in `stage/web/src/teleop.ts:128` if now redundant.
- **`shared/ui/src/dom.ts` & `shared/ui/src/graph.ts`:**
  - Guard `DOM.render` cleanup (`dom.ts:89-90`) with `if (node.parentNode === parent) parent.removeChild(node)`.
  - Resolve `var(--_*)` color tokens via `getComputedStyle(canvas)` in `graph.ts:22-33,121` instead of normalizing on a detached canvas where CSS variables silently turn into `#000000`.
- **Mechanical proofs:**
  - Strengthen `shared/test/embed-contract.ts`: assert `shadowRoot` contains no player DOM when detached (remove the `!element.isConnected` skip at line 178); assert mounted shadow DOM renders no page landmark elements (`main, header, footer, nav`) so embeds never conflict with host-page landmarks (fixing `<main>` in `world/web/src/view.html:1`, updating the passing fixture in `shared/test/embed-contract.isolated.test.ts:39` from `<main>` to `<div>`, and adding a refused fixture case that renders a landmark); test `full` layout and `compact` ↔ `full` toggling on `compact-default`/`full-default` elements; assert no leaked `Manual` clock timers or `ResizeObserver`/`IntersectionObserver` instances in `Page.held`; close `alone.connection` and `branded.connection` in the theme test (lines 331–348).
  - Expand `shared/ui/src/control.test.ts` (direct `ControlPublisher` tests, `held: true`, `onStop`, `origin`/`viewerPrefix` changes, `MAX_PENDING` eviction, `start()` failure cleanup) and add unit tests for `dom.ts`, `format.ts`, and `graph.ts` (including CSS custom property colors).

Verification when executing:
- Run `just ci` and `just smoke` (verifying `testEmbedContract` and browser smokes pass across all embeds).

## Related

- [Migrate Boy web controls to ControlPublisher and fix disconnect trap](/quest/m2/boy-web-controls-and-lifecycle.md) - reuses `ControlPublisher`
- [Harden release gating, published-moq invariants, and test harness](/quest/m2/harden-release-invariants-and-harness.md) - packages and checks `@moq/demo-ui`
