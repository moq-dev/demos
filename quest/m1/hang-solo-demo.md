# [S] Add an anonymous solo demo tile to hang.live

## Goal

An anonymous visitor opening a new `hang.live` room alone can click a single **"Add demo stream"** action to drop a live public MoQ broadcast (such as `bbb.hang` on `cdn.moq.dev/demo`) into the WebGL2 room as a movable tile, immediately experiencing spatial WebAudio panning, wobbling tile physics, zoom-driven `sd → hd` simulcast switching, and **Inspect MoQ** before inviting a coworker.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Give solo visitors a one-click live MoQ demo tile inside `hang.live` rather than re-embedding MoQ Boy or dropping strangers into a public room (rejected: re-adding the dropped MoQ Boy tile; auto-joining a public room on `/`).

Implementation guidance:
- Keep `/` a clean start/join page and never auto-connect the demo stream until the user clicks the button (or opts in when alone in `/@room`).
- When toggled on, subscribe to the public demo broadcast (e.g. `cdn.moq.dev/demo` `bbb.hang`) as a local-only virtual peer tile rendered through the exact same `Room` / `Watch` / WebGL2 / spatial WebAudio / `Inspect MoQ` pipeline as a real remote participant, so dragging it pans audio and zooming changes rendition cleanly.
- Make it trivial to dismiss (and auto-offer to remove it when a real second participant joins) without polluting the room's relay broadcasts or requiring Worker token changes.
- Add unit tests in `hang/app/src/room/` covering adding, dragging/panning, and dismissing the demo tile without affecting local publish state.

## Related

- [Add pre-join device preview and layout modes (spatial / grid / speaker)](/quest/m2/hang/prejoin-and-layouts.md)
