# [S] Decide hidden-tab parking for full-mode EmbedElement

## Goal

Settle whether full-mode `@moq/demo-ui` `EmbedElement` instances (`demo.moq.dev/fleet`, `demo.moq.dev/boy`, standalone demo pages) should park media/sensor subscriptions when `document.hidden` is true (with an explicit `backgroundAudio` opt-out for live audio demos like `<moq-voice>` and audio-enabled `<moq-boy>`), and eliminate eager `#own` connection allocation and repeated `findShadowedTokens` regex scans in `shared/ui/src/embed.ts`.

## Plan

Context:
- `shared/ui/EMBED.md` currently specifies hidden-tab and off-screen idling only for `compact` embeds (`shared/ui/src/embed.ts:294, 365-388`). As a result, a background browser tab left open on `demo.moq.dev/fleet` or `demo.moq.dev/boy` keeps live video/LiDAR tracks subscribed permanently, pinning remote GPU rendering/NVENC (`fleet`) and emulators (`boy`) awake via `DemandGate` for an invisible tab.
- Changing full-mode embeds to park on `document.hidden` modifies the published `@moq/demo-ui` embed contract (and would pause background game audio unless opted out), so it requires a maintainer decision, an `EMBED.md` update, and a semver bump in `shared/ui/package.json`.
- Regardless of the full-mode parking decision, `shared/ui/src/embed.ts:132, 138-139, 151-155` eagerly constructs `#own` even when a lent `connection` is assigned (leaving internal signals alive until `FinalizationRegistry` GC) and re-runs `findShadowedTokens(props.css)` regexes on every element instantiation instead of memoizing per stylesheet string.

Implementation guidance (once decided):
- If full-mode hidden-tab parking is approved: observe `document.hidden` in `EmbedElement` for non-compact embeds too, add `EmbedProps.backgroundAudio?: boolean` (enabled for `<moq-voice>` and configurable/audio-active opt-out if desired for `<moq-boy>`), update `shared/ui/EMBED.md` and `testEmbedContract`, and bump `@moq/demo-ui`.
- Instantiate `#own` lazily only when no lent connection is provided (and close cleanly when disconnected/replaced), and memoize `findShadowedTokens` in a `Set<string>`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `just gallery-smoke`.

## Waiting

- Maintainer: Should full-mode `@moq/demo-ui` `EmbedElement` instances park subscriptions on `document.hidden` (updating `shared/ui/EMBED.md` and bumping `@moq/demo-ui`)?
  - Park full-mode video/sensor embeds on `document.hidden` with `backgroundAudio` opt-out for `<moq-voice>` (and active-audio `<moq-boy>` if desired) (Recommended) - stops invisible background tabs from pinning remote GPU/NVENC and emulator resources via `DemandGate` while preserving background voice calls
  - Keep full-mode embeds always active as documented in `EMBED.md`, and ship only the lazy `#own` + `findShadowedTokens` memoization fix - avoids changing the published embed contract or interrupting background full-page tabs

## Related

- [Eliminate ControlPublisher timer churn, Stats HUD reflows, Gallery idle sockets, and try-token hangs](/quest/m2/shared-ui-control-and-stats-hot-path.md) - sibling `@moq/demo-ui` and `gallery/` hot-path quest
