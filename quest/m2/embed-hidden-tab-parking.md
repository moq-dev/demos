# [S] Park full-mode EmbedElement demos in hidden tabs

## Goal

Full-mode `@moq/demo-ui` `EmbedElement` instances (`demo.moq.dev/fleet`, `demo.moq.dev/boy`, standalone demo pages) park their media and sensor subscriptions while `document.hidden` is true and resume when shown, except `<moq-voice>` and `<moq-boy>` while its sound is on. Also remove the eager `#own` connection allocation and repeated `findShadowedTokens` regex scans in `shared/ui/src/embed.ts`.

## Plan

Decided 2027-01-01 (maintainer, `/quest-run`):
- ✅ Park full-mode embeds on `document.hidden`. Voice calls carry on in the background, and so does Boy while its sound is on (rejected: parking Boy even with its sound on; keeping full-mode embeds always active).
- Publishing the new `@moq/demo-ui` version to npm was not approved. Ask separately.

Context:
- `shared/ui/EMBED.md` currently specifies hidden-tab and off-screen idling only for `compact` embeds (`shared/ui/src/embed.ts:294, 365-388`). As a result, a background browser tab left open on `demo.moq.dev/fleet` or `demo.moq.dev/boy` keeps live video/LiDAR tracks subscribed permanently, pinning remote GPU rendering/NVENC (`fleet`) and emulators (`boy`) awake via `DemandGate` for an invisible tab.
- Changing full-mode embeds to park on `document.hidden` modifies the published `@moq/demo-ui` embed contract (and would pause background game audio unless opted out), so it needs an `EMBED.md` update and a semver bump in `shared/ui/package.json`.
- `shared/ui/src/embed.ts:132, 138-139, 151-155` eagerly constructs `#own` even when a lent `connection` is assigned (leaving internal signals alive until `FinalizationRegistry` GC) and re-runs `findShadowedTokens(props.css)` regexes on every element instantiation instead of memoizing per stylesheet string.

Implementation guidance:
- Observe `document.hidden` in `EmbedElement` for non-compact embeds too, add `EmbedProps.backgroundAudio?: boolean` (always on for `<moq-voice>`, and on for `<moq-boy>` only while its sound is on), update `shared/ui/EMBED.md` and `testEmbedContract`, and bump `@moq/demo-ui`.
- Instantiate `#own` lazily only when no lent connection is provided (and close cleanly when disconnected/replaced), and memoize `findShadowedTokens` in a `Set<string>`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `just gallery-smoke`.

## Related

- [Eliminate ControlPublisher timer churn, Stats HUD reflows, Gallery idle sockets, and try-token hangs](/quest/m2/shared-ui-control-and-stats-hot-path.md) - sibling `@moq/demo-ui` and `gallery/` hot-path quest
