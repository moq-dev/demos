# [S] Harden Hang watch-mode Worker guards, preview smoke, token retry, and UI edges

## Goal

Close the security, deployment-gate, reliability, and UI gaps found in Hang's `?watch` spectator mode (PRs `#183` and `#208`)—enforcing uniform `Sec-Fetch-Site` / `Origin` checks across all Worker token routes, running `?watch` in `deploy-hang.yml`'s preview-URL canary smoke, removing remaining timing races in `watch-relay.ts`, re-signing on `Join.retry()` auth/expiry errors, fixing `WebLayout`'s fixed-canvas occlusion, and polishing spectator controls, autoplay unlock, and active-UI privacy disclosure.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` post-`#176` PR audit):
- ✅ Apply `hang/app/worker/room.ts`'s `Sec-Fetch-Site` cross-site guard (plus mismatched `Origin` rejection when present) uniformly across `join`, `watch`, and `external`, without requiring a JSON `Content-Type` header on `watch`/`external` so older open tabs continue working across rolling deploys (rejected: enforcing `Content-Type: application/json` on headerless `watch`/`external` requests).

Implementation guidance:
- **Worker token route hardening (`hang/app/worker/room.ts`, `room.fuzz.test.ts`):**
  - Enforce the cross-site guard uniformly for `action === "join"`, `"watch"`, and `"external"` (not just `"watch"` at `room.ts:25-27`): reject `Sec-Fetch-Site` when present and not `"same-origin"`/`"none"`, and reject `Origin` when present and mismatched with `new URL(request.url).origin`.
  - Extend `hang/app/worker/room.fuzz.test.ts` to fuzz `Sec-Fetch-Site` and `Origin` headers across all three actions.
  - Handle non-JSON / HTML fallback responses gracefully in `hang/app/src/api.ts:27-38` (showing a clear upgrade/unavailable message instead of raw `SyntaxError: Unexpected token '<'` if an older Worker falls through to SPA `index.html`).
- **Gate deployed preview URLs on `?watch` and harden watch tests (`hang/app/test/{smoke,watch-relay}.ts`, `.github/workflows/deploy-hang.yml`):**
  - Parse `--watch` as an independent flag alongside optional `[index.html]` in `hang/app/test/smoke.ts:17-18` (instead of sharing `process.argv[3]`), and pass `--watch` in `.github/workflows/deploy-hang.yml:65` so the real Cloudflare Worker `/watch` route + `cdn.kixel.ai` relay are gated before 100% promotion.
  - In `smoke.ts:164-193`: assert `response.ok` before `response.json()`, attach error handling to the background `collect` IIFE, and verify completing a muted join after clicking `"Join call"` (`:183-186`).
  - In `hang/app/test/watch-relay.ts:11, 74-77`: split functional confinement assertions (sibling-room isolation, grant inspection, `moq-lite-06` publish downgrade) onto a normal-lifetime token, and mint a dedicated short-lived token right before testing `SessionCode.Expired` (eliminating the 4–5 s CI load race); race `viewer.auth.grant.changed()` against `viewer.closed` so premature session closure fails immediately with the real error instead of hitting `local.ts`'s 20 s timeout.
- **Re-sign on auth/expiry retry & fix `WebLayout` / spectator UX (`hang/app/src/`):**
  - `join.ts:82-88` & `join.test.ts`: when `Join.retry()` sees `Moq.Errors.Session` (`Expired` / `Unauthorized`), trigger a forced re-sign inside the current attempt that installs a fresh token while keeping the live room and active capture devices intact (falling back to `rejoin()` only if the forced re-sign itself is refused, since `rejoin()` calls `stopCapture()` and returns to Prejoin, and waking `Relay.renew` alone skips tokens younger than half-lifetime); add a deterministic test in `join.test.ts`.
  - `layout/web.tsx:7` & `sup.tsx:86-94`: add `relative` to `WebLayout`'s outer container so the fixed `<canvas class="room-canvas bg-black">` (`index.tsx:72`) never paints over `<header>`/`<footer>` during `?watch` connect/error or `<WebGLUnsupported>`; include the room name and a `"Join call"` link on watch errors (`sup.tsx:89-91`).
  - `room/debug.ts:484, 606, 608`: treat `0 ms` RTT and `0 bps` downlink as valid readings (matching `shared/ui/src/stats.ts` from PR `#185`).
  - `room/gesture.ts:44-46, 346-365`, `controls.tsx:50`, `settings.tsx:169-196`: stop showing `"grab"`/`"not-allowed"` drag cursors on remote tiles when `!local` (disable spatial tile dragging for spectators, keeping zoom/pan, or make local-only drag uniform without Remote Control lock checks), and expose `Pixel Ratio` to spectators without exposing profile/Remote Control settings.
  - `controls/actions.tsx:10-12`, `room/volume.ts:121`, `sup.tsx:164-174`, `room/index.ts:157-172`: resume suspended `AudioContext`s inside global and per-peer unmute click handlers (eliminating two-click unmute), add a polite live region (`role="status"`) for `"Tap to enable sound"` (removing `role="status"` from the static `"Watching"` badge at `layout/app.tsx:63`), clear `Speaker.#candidate` on peer departure (`room/space.ts:547`), and add DOM + real-Chromium autoplay-unlock tests (without `--autoplay-policy=no-user-gesture-required`).
  - `components/create.tsx:108` & `prejoin.tsx`: align active-UI privacy copy with `privacy.tsx:96` so participants know anyone with the room URL can also watch silently without appearing in the call.

Verification when executing:
- Run `just ci`, `just hang-smoke`, and `just hang-test-media`.

## Required

- [Coalesce Hang WebGL2 uploads, park idle rAF, and fix compositor starvation](/quest/m2/hang-webgl-upload-and-compositor-starvation.md) - resolves `#207`'s SwiftShader `"Toggle microphone"` click timeout before enabling `--watch` in `deploy-hang.yml`'s preview-URL deploy gate

## Related

- [#184](https://github.com/moq-dev/demos/issues/184) - post-rollout live audience walkthrough for `?watch`
- [Adopt upstream @moq/watch player state and quality in the Inspect MoQ HUD](/quest/m2/hang/adopt-moq-ui-health-hud.md) - later replaces manual `room.suspended` tracking with `player.out.state.audioBlocked`
