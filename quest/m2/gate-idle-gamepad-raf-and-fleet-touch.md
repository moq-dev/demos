# [S] Park Boy and Fleet gamepad rAF loops when idle and fix Fleet touch tap handling

## Goal

Eliminate the unconditional 60 fps `requestAnimationFrame` gamepad polling loops in `boy/web` ([#159](https://github.com/moq-dev/demos/pull/159)) and `fleet/web` ([#130](https://github.com/moq-dev/demos/pull/130)) so mounted embeds achieve zero idle rAF when no gamepad is connected, and fix Fleet's touch `Release`/`Respawn` stray-lift and WebKit double-fire bugs.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Plan a focused `[S]` quest to gate Boy/Fleet gamepad rAF loops on connected gamepads and fix Fleet touch tap handling (coordinating with `/quest/m2/fleet-minimap-and-ui-redesign.md` / PR #174) (rejected: leaving idle 60 fps rAF loops running; dropping touch fixes).

Implementation guidance:
- **Zero idle rAF for gamepad polling (`boy/web/src/ui/components/game-card.ts:144-160`, `fleet/web/src/views.ts:226-231`):**
  - Gate `effect.animate(poll)` on whether at least one gamepad is currently connected (checking `navigator.getGamepads()` on start and reacting to `window` `gamepadconnected` / `gamepaddisconnected` events) plus focus/visibility (`document.hasFocus()` / active card or focused canvas). When zero gamepads are connected, schedule **zero** `requestAnimationFrame` callbacks.
  - **Always emit one final release whenever polling stops** (e.g. calling `setGamepads([])` / clearing held gamepad inputs on `gamepaddisconnected`, canvas/window blur, or visibility hide) so a disconnected or out-of-battery controller never leaves throttle or buttons stuck held.
  - Extract a tiny shared helper in `@moq/demo-ui` (e.g. `pollGamepads(effect, active, onPoll, onStop)`) if both Boy and Fleet share identical lifecycle logic; keep it covered by `shared/test/embed-contract.ts` / unit tests.
- **Fix Fleet touch `Release`/`Respawn` handling & leftover E-Stop residue (`fleet/web/src/views.ts:95-108`, `fleet/web/src/schemas.test.ts:35-41`):**
  - Track the active touch `pointerId` starting on `pointerdown` on the button (`setPointerCapture` or per-button active pointer set) and only fire `act()` on `pointerup` for that same pointer within bounds—preventing a stray swipe/scroll lifted over `Release`/`Respawn` from firing the action.
  - Suppress duplicate `click` after handled touch `pointerup` via a handled flag / timestamp rather than `(event as PointerEvent).pointerType !== "touch"` (which is `undefined` on WebKit/Safari `MouseEvent` clicks and double-fires `Release`/`Respawn`).
  - Reconcile `video_state === "unavailable"` driving gating consistently across touch, keyboard, and gamepad inputs (`views.ts:182` vs `216-231`), and delete the stale E-Stop rollout-compat test in `fleet/web/src/schemas.test.ts:35-41`.
  - Coordinate with `/quest/m2/fleet-minimap-and-ui-redesign.md` (PR #174) if it lands first and moves `PovView` / action buttons.
- Add unit tests proving:
  - Zero `requestAnimationFrame` calls scheduled when `<moq-boy>` card is hovered/expanded or `<moq-fleet>` is mounted with no gamepad connected, polling starts/stops cleanly on `gamepadconnected`/`gamepaddisconnected`, and a disconnect while a stick or button is deflected releases the held input immediately.
  - Touch `pointerdown` outside + `pointerup` inside `Release`/`Respawn` does not trigger, and a touch tap followed by a Safari `MouseEvent` `click` (`pointerType === undefined`) fires exactly once.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just fleet-layout-smoke`, and `just boy-smoke`.

## Related

- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - also edits `fleet/web/src/views.ts`
