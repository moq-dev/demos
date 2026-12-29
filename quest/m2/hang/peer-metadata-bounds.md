# [S] Bound untrusted Hang peer metadata and prevent Space.add leak on duplicate id

## Goal

Enforce finite coordinate clamps and cardinality/string-length bounds on all untrusted remote peer metadata decoded in `hang/app/src/room/metadata.ts` (`LocationSchema`, `LiveSchema`, and `subscribeMessages`), and check for duplicate broadcast IDs before allocating `Broadcast`/`Debug` resources in `hang/app/src/room/space.ts`—so a hostile peer cannot overflow room physics to `Infinity`/`NaN`, inject unbounded maps/arrays/chat strings into DOM/memory, and a buggy caller cannot leak effects on duplicate `Space.add`.

## Plan

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Enforce explicit coordinate clamps and cardinality/length caps directly inside `hang/app/src/room/metadata.ts`'s Zod schemas and `subscribeMessages` decoder, and move `Space.add`'s duplicate check ahead of allocations (rejected: trusting remote peer snapshots/datagrams/chat strings to be small and well-behaved; deferring `subscribeMessages` bounds until upstream `moq-dev/moq#14880` lands in `drop-room-watch-shims.md`). Why: `hang.live` rooms are open and anonymous (`VISION.md`), and `metadata.ts:86` already treats remote publishers as untrusted (`clampScale`), yet leaves coordinates (`1e308`), `applied` arrays, `peers.positions` maps, handles/IDs, and chat strings completely unbounded.

Implementation guidance:
- **Coordinate clamping (`hang/app/src/room/metadata.ts`):**
  - Add `clampCoord(n: number): number` (clamping to `[-2, 2]`, covering visible room coordinates `[-0.5, 0.5]`, existing test fixtures like `{ x: 1 }` in `metadata.test.ts:32`, and offscreen animation radius `2` in `broadcast.ts:154`, while rejecting non-finite numbers via Zod's finite `z.number()` and preventing `1e308` arithmetic overflow / `NaN` in `broadcast.ts:151,240`).
  - Apply `clampCoord` to `PositionShape.x`, `PositionShape.y`, and `LiveSchema.cursor.{x,y}` (clamping cursor to `[-1, 1]` or `[-2, 2]` consistently).
- **Cardinality & string-length bounds (`hang/app/src/room/metadata.ts`):**
  - Bound `window.handle`, `Request.id`, `window.applied` element strings, and `live.peer.handle` (e.g., `z.string().check(z.maxLength(64))`—generated handles/IDs are ~11 chars, leaving generous margin without permitting megabyte keys).
  - Bound `window.applied` array length (e.g., `z.maxLength(128)`) and `peers.positions` entry count (e.g., reject records with `> 128` entries via `.check(z.refine(...))`—covering large rooms while blocking 50k-key snapshot floods).
  - Export `CHAT_MAX_LENGTH = 2000` (UTF-16 code units) from `metadata.ts`. Enforce `maxLength={CHAT_MAX_LENGTH}` on the chat `<input>` in `hang/app/src/controls.tsx` (and clamp/truncate on local send) so honest clients never emit oversized messages.
  - In `subscribeMessages` (`metadata.ts:624`), **truncate** any incoming remote chat string exceeding `CHAT_MAX_LENGTH` (`value.slice(0, CHAT_MAX_LENGTH)`) **without throwing or closing the track**, so an oversized message from an honest participant or older client stays bounded in DOM/memory without permanently killing their chat subscription for the rest of the session (still throwing only on non-string protocol violations).
  - Keep existing behavior on malformed snapshots (end subscription, keeping last valid value) and malformed datagrams (drop packet, log once).
- **Leak-free duplicate guard (`hang/app/src/room/space.ts:288-307`):**
  - Move `if (this.lookup.has(id)) throw new Error(...)` to the very top of `Space.add` BEFORE constructing `new Broadcast(...)`, pushing onto `this.#stack`, and constructing `new Debug(broadcast)`, so a duplicate `add()` leaves zero leaked effects, listeners, or DOM nodes.
- **Tests:**
  - Add regression tests in `hang/app/src/room/metadata.test.ts` (extreme `1e308` coordinates clamped, oversized `applied` / `peers.positions` / handle payloads rejected, oversized chat message truncated while subsequent messages on the same track still arrive), `hang/app/src/controls.test.tsx` (chat input enforces `maxLength`), and `hang/app/src/room/space.test.ts` (duplicate `Space.add` throws without mutating `ordered`/`lookup` or leaking debug DOM). Run `just ci`.

## Related

- [Enforce Hang worker/room boundaries in Biome and harden join, token, and CLI command contracts](/quest/m2/hang/worker-and-join-contract.md) - parallel companion quest hardening Hang's worker/join/CLI boundary
- [Clean up dead Hang scripts, legacy peer compat, and split controls.tsx](/quest/m2/hang/cleanup-and-controls-split.md) - removes legacy non-echoing `id?: string` fallback in `metadata.ts` and `peers.ts`
- [Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims](/quest/m2/hang/drop-room-watch-shims.md) - upstream-waiting cleanup replacing `subscribeMessages` once `@moq/room` ships latest-only `Chat.Consumer` (preserve chat length bound when migrating)
