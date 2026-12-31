# [S] Add mobile touch controls and narrow-embed layout to @moq/demo-fleet

## Goal

Add coarse-pointer multi-touch teleoperation controls and narrow-viewport embed ergonomics to `@moq/demo-fleet` (`fleet/web/`) for all three agent kinds (`car`, `robot`, `drone`) so cutting `moq.dev` over from `<moq-carla>` to `<moq-fleet>` (`moq-dev/moq.dev#455`) delivers mobile driving parity with PR `#116` instead of regressing phone and tablet visitors to keyboard-only.

Non-goals: modifying retiring `carla/web/` (frozen until `/quest/m2/retire-carla.md` deletes it), changing the Fleet wire protocol (`fleet/WIRE.md`), or altering keyboard/gamepad bindings on fine-pointer desktops.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Keep PR `#116` in `carla/web` untouched until `/quest/m2/retire-carla.md` deletes `carla/` wholesale (avoiding a live mobile regression on `moq.dev` before cutover), freeze `carla/` against further feature work, and build mobile touch controls + narrow-embed layout into `@moq/demo-fleet` (rejected: reverting `#116` now; shipping Fleet keyboard/gamepad-only on mobile).

Context:
- [PR #116](https://github.com/moq-dev/demos/pull/116) added multi-touch driving controls and narrow-embed layout exclusively to `carla/web`, while `fleet/web/src/controls.ts` and `fleet/web/src/views.ts` currently support only keyboard and gamepad input.
- `carla/web/src/touch.ts` provides a clean reference pattern for multi-finger `PointerEvent` tracking with `setPointerCapture`, left/right slide switching, and reliable release on `pointerup`, `pointercancel`, `lostpointercapture`, window `blur`, hidden tabs, and lost leases.

Implementation guidance:
- **Multi-touch controller (`fleet/web/src/`):**
  - Implement a dedicated touch-control module wired into `PovView` (`fleet/web/src/views.ts`) and `FleetControl` (`fleet/web/src/controls.ts`) so each touch finger tracks independently without breaking keyboard or gamepad input.
  - Map touch pads cleanly by `AgentKind`:
    - `car` and `robot`: left-thumb Left/Right steering pad (supporting slide-switch between Left and Right) and right-thumb Forward/Reverse/Brake pedals.
    - `drone`: left-thumb planar movement pad (`forward`/`lateral`) and right-thumb altitude/yaw pad (`vertical`/`yaw`).
  - Show touch pads on coarse pointers (`@media (pointer: coarse)`), with at least `48px`–`56px` touch targets (`touch-action: none`, `user-select: none`); keep fine-pointer desktops uncluttered.
  - Release all held touch inputs immediately on `pointerup`, `pointercancel`, `lostpointercapture`, `blur`, `visibilitychange` (hidden), spectator/unavailable states, switching focused agents, and `Release`/`E-Stop`/`Respawn`.
- **Narrow-embed layout (`fleet/web/src/style.css`, `fleet/web/src/views.ts`):**
  - Ensure `<moq-fleet>` fills narrow containers down to `320px` wide without overflow in both default and `compact` stages, keeps HUD text at least `12px`, and gives action buttons (`E-Stop`, `Resume`, `Respawn`, `Release`, `CompactSwitcher`) at least `44px` touch targets on coarse pointers.
- **Verification:**
  - Add isolated unit tests covering simultaneous multi-touch steer + throttle, left/right slide switching, drone 4-axis touch mapping, and clean release on `pointercancel`/`lostpointercapture`/`blur`/spectator/agent-switch.
  - Keep `testEmbedContract` passing and extend `fleet/web/smoke.ts` with a narrow mobile-viewport layout check.
  - Run `just ci` and `just check-pack-consumer` (and `just fleet smoke` on a Linux GPU host when available).

## Related

- [Prepare live Fleet deployment, remote smoke, and moq.dev cutover readiness](/quest/m2/fleet-live-cutover.md) - live Fleet deployment unblocking moq.dev#455
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes carla/web once Fleet cuts over
- [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) - replaces `<moq-carla>` with `<moq-fleet>` on moq.dev
