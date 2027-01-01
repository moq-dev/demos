# [S] Decouple demo.moq.dev deploys from external sites, drop unlisted Stage bundle, and pause idle relay watch

## Goal

Make `demo.moq.dev` (`gallery/`, added in [#140](https://github.com/moq-dev/demos/pull/140) and updated in [#167](https://github.com/moq-dev/demos/pull/167)) self-contained to deploy, strip the dead `@moq/demo-stage` (`three` + `@sparkjsdev/spark`) bundle while Stage is unlisted, and park its relay announcement watcher when hidden.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Plan a dedicated `[S]` gallery cleanup quest covering deploy decoupling, dropping the dead Stage bundle, pausing `announced()` when hidden, and dynamic featured poster / embed snippet fixes (rejected: only unblocking external links; leaving gallery as-is).

Implementation guidance:
- **Decouple `deploy-gallery.yml` from external sites (`gallery/smoke.ts`):**
  - Remove live HTTP fetches of external `kind: "link"` targets (`moq.dev`, `hang.live`, `moq.watch`, `moq.pub`) from `gallery/smoke.ts:78-87, 99` so an unrelated site outage cannot block deploying `demo.moq.dev`. Keep link URL/attribute checks local against the rendered HTML and `/demos.json`.
- **Drop dead `@moq/demo-stage` bundle while Stage is in `local`:**
  - Remove `"@moq/demo-stage": "workspace:*"` from `gallery/package.json:21` (refreshing `bun.lock`), remove `"moq-stage"` from `gallery/src/elements.ts:7` and `gallery/src/demos.ts:26`, drop `.demo--stage moq-stage` in `gallery/src/style.css:289`, clean up the `"moq-stage"` cast in `gallery/smoke.ts:41`, and remove `stage/web/**` from `.github/workflows/deploy-gallery.yml:10` so `stage/web` edits do not trigger redundant `demo.moq.dev` deploys. Re-add Stage to `gallery/` only when Stage goes live again.
- **Park idle relay watching without stale badges (`gallery/src/main.ts:27-43`):**
  - Scope/park `showLive` so `connection.announced()` stops while `document.hidden` or on `pagehide` instead of holding an unbounded root-relay watcher open indefinitely in background tabs.
  - On resume (`visibilitychange` to visible or `pageshow` after bfcache restore), start a fresh watch and clear `"Live"` badges for broadcasts absent from the fresh watch once initial sync completes, so a broadcast that went offline while hidden does not stay falsely marked `"Live"`.
- **Dynamic featured poster & accurate embed snippet (`gallery/src/render.ts`, `gallery/src/style.css`):**
  - Stop hardcoding `background: url("/posters/fleet.jpg")` in `gallery/src/style.css:153`; derive the featured poster from `demos[0].slug` in `gallery/src/render.ts` (e.g. via a CSS custom property or inline style) so changing display order doesn't show the wrong poster.
  - Align the generated "Put it on your site" snippet (`gallery/src/render.ts:106-112`) with `shared/ui/EMBED.md:118-122` and the `"Host media under a strict CSP"` section (`EMBED.md:155+`), pointing to `/assets/` + `@moq/watch` setup for CSP / libav fallback.
- Add/update tests in `gallery/src/demos.test.ts` and `gallery/local-smoke.ts` covering local link validation, no `@moq/demo-stage` chunk in `gallery/dist`, and `showLive` visibility pause + stale-badge clearing on resume.

Verification when executing:
- Run `just ci` and `just gallery-smoke` (or `bun run --cwd gallery smoke:local`).
