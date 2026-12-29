# [S] Clean up dead Hang scripts, legacy peer compat, and split controls.tsx

## Goal

Delete dead pre-monorepo scripts in `hang/scripts/`, remove legacy non-echoing peer-move compatibility branches in `hang/app/src/room/peers.ts` and `hang/app/src/room/metadata.ts`, and split the 851-line `hang/app/src/controls.tsx` monolith into focused modules with all existing unit tests and `just ci` green.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Run immediately-actionable Hang deletions and decomposition now without waiting on upstream `@moq/*` changes, while tracking the `@moq/room`/`@moq/watch`/`@moq/net` shim deletions separately in [`drop-room-watch-shims.md`](/quest/m2/hang/drop-room-watch-shims.md).

Implementation guidance:
- **Delete dead pre-monorepo scripts (`hang/scripts/`):**
  - Remove `hang/scripts/check-public-types.ts` (references retired `moq/js/` git submodule), `hang/scripts/check-export-docs.ts` (unreferenced outside archived `hang.live` repo), and `hang/scripts/spread.ts` (unreferenced). Verify nothing in `justfile`, `package.json`, `.github/`, or `hang/` invokes them before deleting `hang/scripts/`.
- **Drop legacy non-echoing peer compatibility (`hang/app/src/room/peers.ts`, `hang/app/src/room/metadata.ts`):**
  - All `hang.live` rooms are stateless and ephemeral (`hang/VISION.md`), so every live client speaks the echoing move-ID protocol. Remove the "older peer sends no ID" fallback branches in `peers.ts` (`request`, `settle`, `Inbox.receive`) and update `hang/app/src/room/peers.test.ts` and `hang/app/src/room/metadata.isolated.test.ts` accordingly.
- **Split `hang/app/src/controls.tsx` (851 LoC):**
  - Extract cohesive sub-modules under `hang/app/src/controls/` (or sibling files): capture device controls (`Microphone`/`Camera`/`Screen` + `CaptureStatus` + device toast/popover), `Chat` composer & keyboard shortcut handling, `LayoutPicker`, and secondary actions (`Inspect`/`Volume`/`Advanced`/`Fullscreen`), keeping `Controls` and `failure` exported cleanly so `controls.test.tsx` and room consumers stay concise and readable.
- Verify `bun run --cwd hang/app check`, `bun run --cwd hang/app test`, and `just ci`.

## Related

- [Drop Hang @moq/room, @moq/watch, and @moq/net workaround shims](/quest/m2/hang/drop-room-watch-shims.md) - upstream-gated companion cleanup for `room/watch.ts`, `room/local.ts`, and `room/metadata.ts`
- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - upstream-gated companion cleanup for `room/debug.ts` and `room/health.ts`
