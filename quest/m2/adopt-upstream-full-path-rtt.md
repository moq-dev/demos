# [S] Display upstream full-path publisher RTT, hop count, and broadcast stats across demos

## Goal

Once upstream `moq-dev/moq` ships broadcast-scoped aggregated `PROBE(path)` ([moq-dev/moq#15136](https://github.com/moq-dev/moq/issues/15136)) and relays on `cdn.kixel.ai` support it, wire true multi-hop full-path publisher RTT (alongside relay hop RTT, hop count, and broadcast viewer/bottleneck stats if exposed) into `@moq/demo-ui/stats` and Hang's `Inspect MoQ` overlay so every viewer—including read-only spectators on `moq.watch`, Fleet, MoQ Boy, and Voice AI—sees real end-to-end network RTT to the publisher in O(1) without viewer ping fan-in.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` network stats review):
- ✅ Consume generic broadcast-scoped aggregated `PROBE(path)` from published `@moq/net` / `@moq/watch` once [moq-dev/moq#15136](https://github.com/moq-dev/moq/issues/15136) lands rather than maintaining per-demo ping tracks or clock-skewed timestamp hacks (rejected: per-demo viewer→publisher ping broadcasts, which fail for read-only `moq.watch` viewers and create O(N) fan-in on publishers).

Implementation guidance:
- Bump only the `@moq/net` / `@moq/watch` (and matching `moq-net` / `moq-tokio` if publisher-side changes are needed) packages required to expose broadcast-scoped `PROBE(path)` cumulative RTT / hop count / aggregate viewer stats (leaving unrelated breaking `0.23` migrations to their dedicated quests).
- Update `@moq/demo-ui/stats` (`shared/ui/src/stats.ts`) to subscribe to the active broadcast's upstream path RTT while active (showing **Publisher RTT** in the compact pill by default, with `Publisher RTT (N hops)` + `Relay hop RTT` + `Control/App RTT` breakdown and global viewer count / bottleneck clarity inside the expanded popover, falling back gracefully to `Relay RTT` when talking to an older relay or single-hop local relay).
- Update Hang's `Inspect MoQ` (`hang/app/src/room/debug.ts`) so each remote participant tile's `#delivery` panel displays real full-path `Me ↔ Relay(s) ↔ Peer` RTT (and hop count) instead of approximating end-to-end latency from local `connection.probe.rtt` (`debug.ts:465`).
- Add unit tests covering full-path RTT display, hop breakdown, and graceful fallback when upstream path RTT is absent, plus a local browser smoke verifying the path RTT readout renders end-to-end.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `just smoke` (which includes `just hang-test-media` for Hang).

## Required

- [Add shared @moq/demo-ui network stats pill and popover across flagship demos](/quest/m2/shared-network-stats-hud.md) - provides the shared `@moq/demo-ui/stats` HUD that surfaces full-path RTT across embeds

## Waiting

- moq-dev/moq: [moq-dev/moq#15136](https://github.com/moq-dev/moq/issues/15136) lands and is published on npm (`@moq/net` / `@moq/watch`) and crates.io (`moq-net` / `moq-tokio`), exposing broadcast-scoped aggregated `PROBE(path)` cumulative publisher RTT (and hop count), and `cdn.kixel.ai` relays support it. Check: `gh issue view 15136 --repo moq-dev/moq` reports `CLOSED` and published `@moq/net` / `@moq/watch` type definitions expose broadcast path RTT.

## Related

- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - sibling Hang `Inspect MoQ` upstream upgrade
- [Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims](/quest/m2/hang/drop-room-watch-shims.md) - dedicated Hang `0.23` migration quest
- [Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - dedicated `moq-video` `0.23` bump quest
