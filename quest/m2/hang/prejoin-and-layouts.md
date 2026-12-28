# [M] Add pre-join device preview and layout modes (spatial / grid / speaker)

## Goal

Opening `/@room` on `hang.live` offers a fast, zero-login pre-join preview to check camera, microphone, and display name before publishing into the room (while still letting a visitor skip straight in muted with one click), and once in the room provides a toolbar switch between **Spatial** (default WebGL2 wobbling canvas), **Grid** (clean auto-tiled call layout), and **Speaker / Screen Share** (focused active tile + compact strip) layouts.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Add stateless pre-join device preview and spatial/grid/speaker layout modes so an evaluator who tries `hang.live` alone can immediately send the `/@room` link to coworkers for a real call without hitting friction (rejected: keeping no pre-join preview and spatial-only layout).

Implementation guidance:
- **Pre-join device preview (`hang/app/src/`):**
  - Keep it stateless and instant (no accounts, no server round-trips, camera/mic stay off until toggled on or explicitly enabled in preview, respecting `moq.dev`/`hang` privacy rules).
  - Reuse existing device selection (`hang/app/src/settings.tsx`) and local preview capture so entering the room transfers the chosen devices cleanly without double-prompting.
  - Remember the visitor's preferred name and device IDs in local storage as today.
- **Layout modes (`hang/app/src/room/`):**
  - Keep **Spatial** as the default signature mode (WebGL2 wobbling tiles, dragging, spatial WebAudio panning).
  - Add **Grid** (auto-arranged non-overlapping tiles sized to the viewport, still rendered on the same WebGL2 pipeline with on-demand simulcast pixel budgets) and **Speaker / Screen** (automatically promotes a screen share or active speaker to the main stage with remaining tiles in a low-res SD strip, explicitly exercising MoQ's pull-on-demand rendition switching!).
  - Persist layout preference per session and keep keyboard/mobile toolbar ergonomics clean.
- Add unit tests in `hang/app/src/` covering layout geometry computation, screen-share auto-focus, and pre-join device handoff, and update `hang/app/test/smoke.ts` for the pre-join entry step (verifying camera and microphone remain off on entry unless explicitly toggled on in preview).

## Related

- [Add an anonymous solo demo tile to `hang.live`](/quest/m1/hang-solo-demo.md)
