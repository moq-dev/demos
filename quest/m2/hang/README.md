# Stateless full-featured conferencing on `hang.live`

## Goal

Deliver a complete, anonymous, zero-login conferencing experience on `hang.live`—combining Hang's signature spatial WebGL2 canvas with the practical features needed for a real coworker call (pre-join device preview, grid/speaker + spatial layout modes, live captions from `kixel.ai`, upstream `@moq/watch` health HUD, reliable camera reopen, and capped external ingest).

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Keep `hang.live` stateless and login-free (`/@room` guest identity, no accounts/OAuth/D1/R2) while expanding it into a full-featured conferencing showcase and migrating the still-open `m2` quests from `moq-dev/hang.live` (rejected: adding accounts/persistent rooms/host auth; leaving Hang without pre-join preview or grid/speaker layouts).
- `hang/VISION.md` was updated alongside this plan to reflect stateless full-featured conferencing and solo demoability.
- All migrated quests consume published `@moq/*` npm packages rather than the retired `moq/` git submodule.

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Reframe `hang/VISION.md` anti-goals to continue rejecting SaaS sprawl and manual UI knob clutter while allowing bold MoQ-native showcases (such as read-only `?watch` town-hall fan-out on the same room prefix) and automated zero-human preview-URL smoke deploys with instant rollback (rejected: keeping the demand gate against `?watch` town-hall mode and banning automated preview-URL deploy verification as "staging/release ceremony").

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Move Hang's post-cutover showcase expansions ([hang-live-captions.md](/quest/m4/hang-live-captions.md) and [hang-watch-mode.md](/quest/m4/hang-watch-mode.md)) to `m4`, keeping `m2/hang/` focused on `0.23` upstream adoption, shim deletions, and the relay-gated external rate cap.
