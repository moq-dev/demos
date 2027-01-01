# [M] Add shared @moq/demo-ui network stats pill and popover across flagship demos

## Goal

Give visitors live RTT and network diagnostics across the interactive embed demos (`fleet/`, `boy/`, `voice/`) through one shared `@moq/demo-ui` component—an unobtrusive compact live pill (`RTT · bitrate · QUIC/QMux`) that expands into a Midnight Tide Network Stats popover with RTT breakdown, live sparklines, transport counters, buffer/delay, and decoder loss/stalls—with zero idle polling when hidden, paused, disconnected, or unmounted.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` network stats review):
- ✅ Build one shared `@moq/demo-ui/stats` compact live pill + expandable Midnight Tide popover reused across Fleet, MoQ Boy, and Voice AI, while keeping Hang's existing `Inspect MoQ` overlay (`hang/app/src/room/debug.ts`), letting upstream `@moq/watch/ui` and `@moq/publish/ui` own the Stats tabs on `moq.watch`/`moq.pub` (avoiding duplicate panels), skipping retiring `carla/` and `pointcloud/`, and leaving `stage/` optional while its Azure VM is deallocated (rejected: per-demo hand-rolled stats panels, duplicating `<moq-watch-ui>`/`<moq-publish-ui>` Stats tabs in `sites/`, or hiding all metrics behind an opt-in button with no live readout).
- ✅ Ship immediately on published `@moq/net` / `@moq/watch` APIs (relay `probe.rtt`, transport `stats()`, `transport`, decoder stats, and application control echo RTT), and structure the RTT section cleanly for upstream full-path publisher RTT + hop count / aggregate viewer count once [moq-dev/moq#15136](https://github.com/moq-dev/moq/issues/15136) lands (`/quest/m2/adopt-upstream-full-path-rtt.md`) (rejected: blocking all network stats UI on upstream protocol changes or adding throwaway per-demo ping tracks).

Implementation guidance:
- **Extend `BorrowedConnection` (`shared/ui/src/embed.ts`, `shared/ui/EMBED.md`, `shared/test/embed-contract.ts`):**
  - Expose read-only `transport`, `liveness`, `sample` (`Derived` getters) and `stats: () => Promise<Moq.Connection.Stats | undefined>` on `BorrowedConnection` (preserving the frozen read-only boundary with zero close/retarget/mutate handles, and handling `undefined` cleanly while disconnected). Update `shared/ui/EMBED.md` and `shared/test/embed-contract.ts` to document and test the new fields.
- **Shared `NetworkStatsHud` (`shared/ui/src/stats.ts`, `shared/ui/src/stats.css`, `shared/ui/package.json`):**
  - Export `@moq/demo-ui/stats` (updating `shared/ui/package.json` exports and verifying via `just check-pack-consumer`).
  - **Compact live pill:** unobtrusive Midnight Tide button showing the best available RTT (clearly labeling `control` echo RTT when actively driving/playing vs `relay` hop RTT from `probe.rtt`), live aggregate bitrate (`formatBitrate`), and transport badge (`QUIC` for `webtransport`, `QMux` for `websocket`). Toggleable with `aria-expanded`, `Escape`, and outside-click dismiss; stop propagation of handled keys (`Enter`, `Space`, `Escape`) inside the pill button and open popover so document-wide demo key handlers (such as `boy/web/src/ui/components/game-card.ts:93`) do not intercept them. On `compact` and 320–390 px coarse-pointer layouts, shorten to a minimal pill/icon so it never overlaps touch pads or action buttons.
  - **Expandable popover:**
    - **RTT section:** App/Control RTT (when supplied by the demo) + Relay hop RTT (`probe.rtt` / `sample.rtt`), plus an optional Publisher Path RTT / hops slot ready for `/quest/m2/adopt-upstream-full-path-rtt.md`.
    - **Transport & link:** `WebTransport / QUIC` vs `WebSocket / QMux`, datagram capability, downlink estimate (`probe.estimatedRecvRate`), uplink estimate (`estimatedSendRate`), packet/byte loss, and credit stalls (`creditStalls` / `creditStalled`).
    - **Media & sparklines:** reuse `graph()` from `shared/ui/src/graph.ts` (using resolved hex/computed colors so sparklines work cleanly inside Shadow DOM even before `/quest/m2/harden-embed-and-control-ui.md` lands) for RTT, Bitrate, and FPS (or Audio Jitter for audio-only Voice), plus playout buffer/delay and video/audio late, stall, and underrun counters.
    - **Optional extra rows slot** so demos can surface domain stats cleanly inside the same drawer (e.g. Boy's emulator location/uptime, Voice's buffer-ahead, Fleet's rendition/encoder capacity).
  - **Strict idle & timer discipline (`@moq/clock`):** drive polling via `effect.interval` only while active. While the collapsed pill is visible and connected, hold an active `connection.probe.subscribe(() => {})` subscription (matching `hang/app/src/room/debug.ts`, since `@moq/net` only requests PROBE updates while `probe` has a subscriber) and redraw the pill at **1 Hz** without invoking `connection.stats()` or drawing sparklines. Enable **250 ms** sparklines plus `connection.sample` / `connection.stats()` sampling **only while the popover is expanded**. Stop all timers and subscriptions immediately when paused, hidden, disconnected, or unmounted.
- **Wire into active interactive embed demos:**
  - **Fleet (`fleet/web/`):** Mount `NetworkStatsHud` inside `<moq-fleet>` feeding `Watch.Player` video stats, `FleetControl` RTT, rendition/capacity info, and any active sensor-track kbps (coordinating cleanly with `/quest/m2/fleet-minimap-and-ui-redesign.md` if landed); update `fleet/web/layout.ts` (`just fleet-layout-smoke`) and `fleet/web/{smoke,remote-smoke}.ts` so selectors and 320/390 px compact touch checks stay green.
  - **MoQ Boy (`boy/web/`, `boy/rs/`):** Mount `NetworkStatsHud` on expanded `<moq-boy>` feeding `Watch.Player` video/audio stats, delay, and emulator info alongside `stats-panel.ts`, and verify `Enter`/`Escape` on the pill/popover do not trigger Start or collapse the expanded game (`game-card.ts:93`). Building on `ControlPublisher` from `/quest/m2/boy-web-controls-and-lifecycle.md`, add an optional, additive `seq` / `sent_ms` echo on `boy/rs` ↔ `boy/web` button commands so `ControlPublisher.echo()` reports clean end-to-end control RTT separate from playout buffer.
  - **Voice AI (`voice/`):** Have `VoiceSession` (`voice/src/session.ts:315`) expose a read-only `BorrowedConnection` signal for the active call's own `Net.Connection` (`callConnection`), feed `NetworkStatsHud` from `callConnection` during an active call (so RTT, transport badge, loss, uplink estimate, and credit stalls reflect the real call link rather than the near-idle `voice/status` connection), and fall back to the borrowed status connection while idle. Surface live caller/agent audio stats (bitrate, buffer-ahead, late frames, underruns) without cluttering `compact` mode.
- **Mechanical proofs:**
  - Add unit tests in `shared/ui/src/stats.isolated.test.ts` using `Manual` clock and a mock `BorrowedConnection` proving: zero active timers and subscriptions when paused, hidden, disconnected, or unmounted; 1 Hz collapsed pill redraw with active `probe` subscription and zero `stats()` calls; 250 ms expanded sparkline and `stats()` polling (handling `stats() -> undefined` cleanly); `Escape`/`Enter`/outside-click toggle with propagation stopped; transport/RTT/counter formatting; and `BorrowedConnection` read-only freeze.
  - Add unit tests in `boy/web` (for `Enter`/`Escape` key isolation on the pill/popover and `ControlPublisher.echo()` RTT) and `voice/` (verifying `NetworkStatsHud` switches from status connection to `callConnection` during a call), and update `shared/test/embed-contract.ts` and `fleet/web/layout.ts`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just fleet-layout-smoke`, and `just smoke-fast`.

## Required

- [Migrate Boy web controls to ControlPublisher and fix disconnect trap](/quest/m2/boy-web-controls-and-lifecycle.md) - moves `boy/web` onto `ControlPublisher` so Boy's control RTT reuses `ControlPublisher.echo()` cleanly

## Related

- [Display upstream full-path publisher RTT, hop count, and broadcast stats across demos](/quest/m2/adopt-upstream-full-path-rtt.md) - lights up full-path RTT and viewer count in this HUD once `moq-dev/moq#15136` publishes
- [Rewrite moq-boy emulator loop, bound viewer input, and harden rom.moq.dev Worker](/quest/m2/boy-emulator-and-rom-worker-hardening.md) - sibling `boy/rs` input/status rewrite and golden vectors
- [Harden EmbedElement, ControlPublisher, and shared/ui helpers](/quest/m2/harden-embed-and-control-ui.md) - sibling `@moq/demo-ui` `graph()` CSS token and embed contract hardening
- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - sibling `<moq-fleet>` UI layout
- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - Hang's existing `Inspect MoQ` overlay
