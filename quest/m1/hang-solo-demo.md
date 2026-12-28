# [S] Add an anonymous solo demo tile to hang.live

## Goal

An anonymous visitor opening a new `hang.live` room alone can click a single **"Add demo stream"** action to drop a live public MoQ broadcast (such as `bbb.hang` on `cdn.moq.dev/demo`) into the WebGL2 room as a movable tile, immediately experiencing spatial WebAudio panning, wobbling tile physics, zoom-driven rendition switching (when the demo source advertises multiple renditions), and **Inspect MoQ** before inviting a coworker.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Give solo visitors a one-click live MoQ demo tile inside `hang.live` rather than re-embedding MoQ Boy or dropping strangers into a public room (rejected: re-adding the dropped MoQ Boy tile; auto-joining a public room on `/`).

Implementation guidance:
- Keep `/` a clean start/join page and never auto-connect the demo stream until the user clicks the button (or opts in when alone in `/@room`).
- Because the room's main `Moq.Connection` and token are scoped to `hang/<room>` (`hang/app/worker/room.ts`), open a dedicated, subscribe-only `Moq.Connection` to `https://cdn.moq.dev/demo` only while the demo tile is enabled (closing it cleanly when dismissed), and pass it into a local-only virtual peer/tile rendered through the same `Room` / `Watch` / WebGL2 / spatial WebAudio / `Inspect MoQ` pipeline as a real remote participant.
- Verify `bbb.hang` on `cdn.moq.dev/demo` publishes a multi-rendition ladder (so zooming triggers `sd → hd` simulcast shifts); if it currently publishes a single rendition, note that in the PR and rely on spatial panning, wobbling physics, and Inspect MoQ telemetry without claiming a fake rendition switch.
- Make the tile trivial to dismiss (and auto-offer to remove it when a real second participant joins) without polluting the room's relay broadcasts or requiring Worker token changes.
- Add unit tests in `hang/app/src/room/` covering adding, dragging/panning, and dismissing the demo tile and tearing down its dedicated subscribe-only connection without affecting local publish state.

## Related

- [Add pre-join device preview and layout modes (spatial / grid / speaker)](/quest/m2/hang/prejoin-and-layouts.md)
