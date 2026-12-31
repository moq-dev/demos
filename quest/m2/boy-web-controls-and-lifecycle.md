# [S] Migrate Boy web controls to ControlPublisher and fix disconnect trap

## Goal

Fix the non-compact `<moq-boy>` blank-screen trap when an expanded game goes offline, replace `boy/web/src/game.ts`'s hand-rolled command publisher with `@moq/demo-ui/control` (`ControlPublisher`), unify keyboard/gamepad/on-screen button holds onto ref-counted Pointer Events, and cover all lifecycle and multi-device input invariants with isolated tests.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Replace `boy/web/src/game.ts:346-391`'s hand-rolled command route lifecycle with `@moq/demo-ui/control`'s `ControlPublisher` (parameterizing track name/deltas if needed) rather than patching `FEEDBACK_IDLE` and unhidden route announcements locally (rejected: keeping duplicate viewer-command plumbing in `boy/web` separate from `world/web`, `fleet/web`, and `stage/web`).
- ✅ Move reference-counted per-source button holds (`hold(source, button)` / `release(source)`) onto `Game` and switch on-screen buttons in `controls.ts` to Pointer Events with `setPointerCapture` (rejected: leaving `game-card.ts`'s `held` map disconnected from `controls.ts`'s `mousedown`/`mouseleave` mutations).

Implementation guidance:
- **Expanded-game disconnect & tuner safety (`boy/web/src/element.ts`, `boy/web/src/ui/components/tuner.ts`):**
  - When `entry.kind === "absent"` removes `id` in `element.ts:121-127`, clear `this.expanded` in non-compact mode only after a `@moq/clock` grace period matching compact `tuner.ts:37` (1 s `GRACE`), while also ensuring a Back control remains usable if the expanded card is missing — preserving seamless auto-resume across brief disconnects/restarts while preventing a permanent blank-screen trap when the game stays offline.
  - Guard `.boy__next` in `tuner.ts:47-51` when `games.length === 0` to avoid `% 0` → `NaN`.
- **Command publishing & status lifecycle (`boy/web/src/game.ts`, `shared/ui/src/control.ts`):**
  - Migrate `Game`'s command broadcast (`#feedbackActive`, `#runFeedbackIdle`, `#runCommands`, `#runCommandTrack`) onto `ControlPublisher` with `held: this.heldButtons.size > 0` so holding a button past 60 s never drops the command route and routes announce `{ hidden: true }` until the initial snapshot exists.
  - Clear `this.status.set(undefined)` in `Game.#runStatus` (`game.ts:310-313`) when `!active` so stale uptime, latency, players, and reset votes do not persist across disconnects/restarts.
- **Multi-device input & host-page isolation (`boy/web/src/ui/components/{controls,game-card}.ts`):**
  - Track holds by input source (`keyboard`, `gamepad`, `pointer:<id>`) on `Game` and use `pointerdown`/`pointerup`/`pointercancel` + `setPointerCapture` on on-screen buttons (`controls.ts:152-174`) so passing the cursor over a button (`mouseleave`/`mouseup`) cannot release active keyboard/gamepad holds.
  - In `game-card.ts:94-106`, ignore `document` `keydown` events when `event.target` (or `composedPath()[0]`) is an editable host element (`<input>`, `<textarea>`, `<select>`, `isContentEditable`) so non-compact `<moq-boy>` does not steal typing from the host page.
- **Mechanical proofs:**
  - Add isolated DOM + `Manual` clock tests covering: removing the currently expanded game while another remains online in non-compact mode; holding a button continuously past 60 s without dropping the command route; simultaneous keyboard + on-screen pointer hover/release; typing into a host `<input>` without triggering game buttons; empty-games `.boy__next` click; and clearing `Game.status` on disconnect.

Verification when executing:
- Run `just ci` and `just boy-smoke`.

## Related

- [Harden EmbedElement, ControlPublisher, and shared/ui helpers](/quest/m2/harden-embed-and-control-ui.md) - shared `ControlPublisher` error-path hardening
- [Rewrite moq-boy emulator loop, bound viewer input, and harden rom.moq.dev Worker](/quest/m2/boy-emulator-and-rom-worker-hardening.md) - companion `boy/rs` and `rom.moq.dev` Worker quest
