# [M] Add read-only ?watch town-hall spectator mode to hang.live

## Goal

Let any participant share a read-only `hang.live/@<room>?watch` link so an arbitrary number of anonymous spectators can watch a Hang room over MoQ CDN fan-out with zero prejoin/camera/microphone prompts, zero publish grant, and zero participant slot overhead—delivering `hang/VISION.md`'s flagship "WebRTC cannot do this" unified conferencing + spectator fan-out showcase on one room prefix.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Add a dedicated `m4` quest for Hang read-only `?watch` town-hall spectator mode, delivering the MoQ-native capability explicitly carved into `hang/VISION.md` and `quest/m2/hang/README.md` on 2026-12-29 (rejected: leaving `?watch` mode untracked in the backlog).

Implementation guidance:
- **Subscribe-only Worker route (`hang/app/worker/room.ts`, `hang/app/dev/room-tokens.ts`, `hang/app/src/protocol.ts`, `hang/app/src/api.ts`):**
  - Add `POST /room/:room/watch` alongside `/join` and `/external`: validate `:room` with `Protocol.isValidRoom`, mint a short-lived (`LIFETIME`) token with **subscribe scoped strictly to this room only, whatever the token root** (mirroring `/join`'s room-scoped subscribe grants—`[""]` while tokens are rooted at `<RELAY_PREFIX>/<room>`, or scoped to `<room>` and its derivative captions path if `hang-live-captions.md` re-roots tokens at `RELAY_PREFIX`—never an unscoped wildcard across rooms) and **no** `publish` grant, and return `{ relay, token, lifetime: LIFETIME }` with `Cache-Control: no-store`. Fail closed so a watch token can never publish media, chat, or cursor tracks and can never discover or read another room.
  - Keep spectators strictly publish-free (no per-spectator presence broadcast, so fan-out stays O(1) per room rather than O(N) on large town halls); surface aggregate viewer counts via relay stats (`connection.viewers` / upstream `PROBE(path)` in `/quest/m4/adopt-upstream-full-path-rtt.md`) once available rather than minting a presence publish grant.
  - Extend `Protocol` and `Join` (`hang/app/src/join.ts`) so `Grant.path` is optional and `Join` keeps `identity` `undefined` when renewing subscribe-only watch tokens.
- **Zero-friction spectator UX (`hang/app/src/index.tsx`, `hang/app/src/sup.tsx`, `hang/app/src/controls.tsx`, `hang/app/src/room/`):**
  - Parse `?watch` on `/@<room>` (enabled when `watch` is present except `?watch=0` and `?watch=false`).
  - In watch mode, skip `<Prejoin>`, never instantiate camera/microphone/screen capture or call `getUserMedia`, and join immediately using `Api.watch(room, signal)` with `Local` disabled/unmounted.
  - Render the full WebGL2 spatial / grid / speaker canvas, keep **Inspect MoQ**, layout switching, speaker volume, and solo demo controls working, and rely on the existing `"Tap to enable sound"` banner when browser autoplay suspends remote audio contexts.
  - Display a crisp **"Watching"** badge and a one-click **"Join call"** button (navigating to `/@<room>` without `?watch`) so a spectator can step onto stage cleanly.
  - Add a **"Copy watch link"** option in the room share/invite controls (`hang/app/src/controls.tsx`) producing `https://hang.live/@<room>?watch`.
- **Verification & mechanical proofs:**
  - Add Worker tests in `hang/app/worker/room.test.ts` verifying `/room/:room/watch` mints strictly subscribe-only tokens (`publish` absent), enforces room-name validation, scopes subscribe strictly to the requested room (proving a watch token minted for room A cannot authorize subscribing to room B), and sets `Cache-Control: no-store`.
  - Add Happy DOM tests verifying `?watch` skips `<Prejoin>`, never calls `getUserMedia`, leaves `identity` unset, renders remote peers, and switches cleanly to active join via `"Join call"`.
  - Extend `hang/app/test/local.ts` (`just hang-smoke`) to open a `?watch` spectator tab alongside a publishing participant and prove the spectator receives live video/audio while publishing zero broadcasts.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`.

## Related

- [Live captions from kixel.ai transcripts](/quest/m4/hang-live-captions.md) - sibling post-cutover Hang showcase on the same room prefix
- [Display upstream full-path publisher RTT, hop count, and broadcast stats across demos](/quest/m4/adopt-upstream-full-path-rtt.md) - gives read-only `?watch` spectators true end-to-end publisher RTT in `Inspect MoQ`
