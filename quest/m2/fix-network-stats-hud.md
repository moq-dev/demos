# [S] Fix NetworkStatsHud telemetry/DOM bugs, CSS layering, and duplicate demo stats

## Goal

Fix the telemetry, sparkline, DOM, and CSS layering issues introduced in [#163](https://github.com/moq-dev/demos/pull/163), drop the unused `MediaStats.publisher` placeholder until upstream full-path RTT ships, and remove the side-effect coupling and duplicate stats readouts in Fleet and Boy.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Plan a dedicated `[S]` cleanup quest covering both `NetworkStatsHud` correctness bugs and its CSS layering, dead `publisher` field, and consumer HUD deduplication (rejected: fixing only correctness bugs while leaving CSS hacks and duplicate HUDs; leaving Stats HUD as-is).

Implementation guidance:
- **Fix `NetworkStatsHud` & `graph.ts` correctness bugs (`shared/ui/src/stats.ts`, `shared/ui/src/graph.ts`):**
  - Replace `||` with `??` at `shared/ui/src/stats.ts:134` so valid `0 ms` loopback/LAN RTT renders as `0 ms` instead of `—`.
  - Fix bitrate/FPS spikes and zero-drops on `#open` toggle (`stats.ts:122-145`): do not divide a tiny sub-interval delta on immediate open/close `tick()` (either only sample rates when elapsed time meets a floor or keep a stable previous sample window across toggle).
  - Fix 1-tick lag and unguarded async `link.stats()` (`stats.ts:178-193`): check `effect.abort.aborted` after `await link.stats()` and trigger an initial read on panel open rather than always rendering 250 ms stale transport stats.
  - Stop rebuilding the entire `<dl>` with `rows.replaceChildren(...)` at 4 Hz (`stats.ts:221-225`); update existing `<dd>` text nodes in place so users can select and copy stats text.
  - Fix mixed-stream bitrate discontinuity (`stats.ts:56-60`): do not silently treat a reset video counter (`b < a`) as `0` bps while computing `total` alongside audio.
  - Update `shared/ui/src/graph.ts:115` to render `undefined` / missing telemetry samples as gaps (line breaks) instead of `0` spikes.
  - Drop speculative `MediaStats.publisher` (`stats.ts:25, 200-203`) until `/quest/m2/adopt-upstream-full-path-rtt.md` unblocks and wires real upstream `PROBE(path)` data.
- **Fix CSS layering (`shared/ui/src/stats.ts`, `stats.css`, `embed.css`):**
  - Stop appending a late `<style>` tag inside `this.element` (`stats.ts:82`) that outranks consumer shadow stylesheets; expose base styles in `@layer` or include them ahead of demo CSS with CSS custom properties for positioning, then delete the ~60 LoC of high-specificity overrides across `boy/web/src/ui/styles/{compact,card}.css`, `fleet/web/src/style.css`, and `voice/src/stage.css`.
- **Remove side-effect coupling & duplicate stats in consumers:**
  - Remove the hidden `latency.set(millis(controller.videoLatency()))` side effect inside `NetworkStatsHud`'s `media()` callback (`fleet/web/src/views.ts:118`, or its `#174` equivalent) so Fleet's stage HUD latency keeps updating independently of whether the stats pill is intersecting.
  - Consolidate overlapping stats fields between `NetworkStatsHud` and Boy's `stats-panel.ts` (`boy/web/src/ui/components/{game-card,stats-panel}.ts`) and Fleet's `.fleet-hud` (coordinating with `/quest/m2/fleet-minimap-and-ui-redesign.md`).
- Add unit tests in `shared/ui/src/stats.isolated.test.ts` and `graph.isolated.test.ts` covering `0 ms` RTT, open/close rate stability, in-place `<dd>` updates (preserving node identity), decoder counter resets, and `undefined` graph gaps.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just boy-smoke`, `just voice-smoke`, and `just fleet-layout-smoke`.

## Related

- [Display upstream full-path publisher RTT, hop count, and broadcast stats across demos](/quest/m2/adopt-upstream-full-path-rtt.md) - will re-introduce `publisher` path RTT once `moq-dev/moq#15136` publishes
- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - also edits `fleet/web/src/views.ts` and `fleet/web/src/style.css`
