# [S] Eliminate Hang forced DOM reflows and batch tile overlays

## Goal

Reduce Hang's DOM layout thrashing from `4–7` forced synchronous reflows per moving tile per frame down to `0` by caching the canvas `DOMRect`, batching dirty tile overlay updates once per frame via compositor-only `transform: translate3d`, decoupling grid layout from z-order, fixing `Debug.#sent`/`fit()` DOM thrash, removing per-step physics allocations, and deferring avatar canvas uploads until visible.

## Plan

Physical budget & baseline:
- **Forced synchronous reflows (`hang/app/src/room/broadcast.ts:206-231`, `chat.ts:42-51`, `name.ts:50-70`, `volume.ts:132-146`, `status.ts:117-122`, `locator.ts:61-65`, `debug.ts:107-133, 232-241`, `cursor.ts:68`, `canvas.ts:220`):** Every `bounds` change (`60 Hz` during drag/zoom/physics) runs `4–6` independent `overlay()` effects per tile that interleave `canvas.element.getBoundingClientRect()` (plus `Chat` `clientWidth/Height` and `Debug` `offsetWidth/Height`) with `style.left/top/width/height` writes—forcing `4–7` synchronous layout reflows × `N` moving tiles × `60 Hz` (`3–10 ms/frame` with 10 tiles). `Cursor` (`cursor.ts:68`) and `Canvas.relative()` (`canvas.ts:220`) also call `getBoundingClientRect()` on every datagram / `mousemove` (`60–240 Hz`). `Debug.#render`'s `fit()` (`debug.ts:107-125`) mutates `row.style.display` and reads `offsetHeight/Width` inside a loop (`O(rows)` reflows per 250 ms resize), and `Debug.#sent` (`debug.ts:319-330`) calls `body.replaceChildren(...)` 4×/s. Target: **0 forced synchronous reflows per frame** and **0 DOM node rebuilds** in `Debug.#sent`.
- **Z-order grid relayout (`space.ts:138, 160-167`):** `#arrange()` subscribes to `this.ordered` and writes fresh `new Bounds` to every tile whenever any tile's z-order changes. Target: subscribe only to tile membership/layout changes and skip no-op `bounds.set`.
- **Physics & avatar churn (`broadcast.ts:234-295`, `physics.ts:55-76`, `space.ts:479-502`, `video.ts:144-156, 186-193`):** Allocates `7–8` `Vector` objects per tile per step (`4,800+` allocs/s for 10 idle tiles), re-runs `#runRenderSize` at `60 Hz` on position-only drags, and allocates up to `1024×1024` (`4 MB`) `<canvas>` + `texImage2D` uploads for avatars completely occluded by live video. Target: **0 allocations/step** in settled physics, scalar mutation in `Broadcast.step()`/`Deform.step()`, and deferred `#uploadAvatar` until `frameOpacity < 1`.

Implementation guidance:
- Cache `canvasRect` on `Canvas`, updating via `ResizeObserver` (which also replaces `canvas.ts:138-142`'s `disconnect()/observe()` DPR workaround by storing last `(inlineSize, blockSize)`) and passive `scroll`/`resize` listeners. Use cached `canvasRect` in `Canvas.relative()`, `Cursor`, and tile overlays.
- Batch all dirty tile overlay position writes in a single post-step pass inside `#frame()`, positioning overlays via compositor-only `transform: translate3d(x, y, 0)` instead of `left`/`top`, and measure `Chat` box dimensions only when message text changes.
- Decouple `Space.#arrange()` from `this.ordered` and skip `tile.bounds.set(...)` when slot bounds are unchanged.
- In `debug.ts` (keeping clear of the remote-viewer polling branch replaced by `adopt-moq-ui-health-hud.md`): reuse `<tr>`/`<td>` nodes in `Debug.#sent` with `setText()` and eliminate interleaved style-write/offset-read reflow loops in `fit()`.
- Mutate scalar `x`/`y` in `Broadcast.step()`/`Deform.step()` (skipping settled physics/deform), subscribe `#runRenderSize` only to size changes, and defer `#uploadAvatar` while `frameOpacity === 1`.
- **Measurement & hillclimb gate:** Record before/after Chromium Performance trace metrics (forced reflow count, style/layout ms/frame, JS alloc rate) with 4+ moving/dragging tiles + open Inspect MoQ panel. Keep only measured gains; revert anything inside noise.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`.

## Related

- [Coalesce Hang WebGL2 uploads, park idle rAF, and fix compositor starvation](/quest/m2/hang-webgl-upload-and-compositor-starvation.md) - sibling Hang WebGL2/compositor hot-path quest
- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - rewrites `debug.ts` viewer-polling branch
- [moq-dev/demos#207](https://github.com/moq-dev/demos/issues/207) - Hang smoke page-stability timeout
