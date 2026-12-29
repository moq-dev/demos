# [S] Restore preview-URL canary deploys for hang.live and moq.pub/moq.watch

## Goal

Deploy `hang.live` and `moq.pub`/`moq.watch` through Cloudflare Workers Versions (`wrangler triggers deploy` when triggers/routes/`preview_urls` change, then `wrangler versions upload` -> live Playwright smoke against each version's preview URL -> `wrangler versions deploy` to 100%, aborting with zero live traffic impact on failure), and delete the stale `just ship` and `hang/scripts/` references left behind from the archived `hang.live` repo.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Gate production Workers deployments (`deploy-hang.yml` and `deploy-sites.yml`) on a live preview-URL Playwright smoke before promoting 100% traffic, with zero manual release ceremony and instant rollback via `wrangler versions deploy` to the previous version (rejected: keeping blind `wrangler deploy --env live` with no pre-traffic verification; adding manual approval gates).

Implementation guidance:
- **`hang.live` canary deploy (`.github/workflows/deploy-hang.yml`, `hang/app/wrangler.jsonc`):**
  - Keep `"preview_urls": true` in `hang/app/wrangler.jsonc`.
  - Replace the direct `wrangler deploy --env live` step in `.github/workflows/deploy-hang.yml` with a staged Workers Versions flow:
    1. Apply trigger/route/`preview_urls` config via `wrangler triggers deploy --env live` (since `wrangler versions upload` does not update triggers, routes, or `preview_urls`).
    2. Upload the built Worker + assets with `wrangler versions upload --env live` (parsing the uploaded version ID and preview URL cleanly from Wrangler's output/JSON).
    3. Enter `nix develop .#smoke` and run `bun run --cwd hang/app smoke <preview-url> dist/index.html` (relative to `hang/app`) so two headless Chromium tabs prove live room join, token signing, WebGL2 rendering, and exact-build asset delivery against `cdn.kixel.ai` before any user sees the version.
    4. Promote the verified version to 100% via `wrangler versions deploy <version-id>@100% --env live --yes`. If the smoke fails, exit non-zero without promoting so live `hang.live` stays untouched.
  - Keep `just hang-deploy` consistent or clearly documented as a manual escape hatch alongside `wrangler versions deploy` rollback.
- **`moq.pub` & `moq.watch` preview-URL smoke (`.github/workflows/deploy-sites.yml`, `sites/{pub,watch}/wrangler.jsonc`, `sites/smoke.ts`):**
  - Enable `"preview_urls": true` on `sites/pub/wrangler.jsonc` and `sites/watch/wrangler.jsonc`.
  - Own `sites/smoke.ts` (mirroring `hang/app/test/smoke.ts`, accepting `<pub-origin> <watch-origin>` so `ci-browser-relay-smoke.md` can later wrap it against a private local relay without file conflicts): open both origins in headless Chromium (via `shared/test/chromium.ts`), verify zero console/page errors, same-origin `/assets/` worklet serving, `X-Robots-Tag: noindex` on staging, `?obs=1` transparent page if present, and a live publish/watch check against the preview deployment (or non-destructive read/playback check when live try-API credentials are absent).
  - Update `.github/workflows/deploy-sites.yml` to run `wrangler triggers deploy` for both `pub` and `watch` (so enabling `preview_urls: true` and any future route changes actually take effect before the first upload), then `wrangler versions upload` -> `bun run --cwd sites smoke <pub-preview-url> <watch-preview-url>` -> `wrangler versions deploy <version-id>@100% --yes` for both `staging` and `live`.
- **Clean up stale `just ship` / `hang/scripts/` references:**
  - Rewrite obsolete `just ship` comments in `hang/app/wrangler.jsonc:10,39` (retaining the note that `wrangler triggers deploy` applies route/`preview_urls` changes), `hang/app/index.html:39`, and `hang/app/test/smoke.ts:20` to describe the workflow's preview-URL version smoke, and remove the dead `scripts/` entry at `hang/README.md:15`.
- **Verification:** Run `just ci`, `just hang-smoke`, and the new `sites/smoke.ts` locally against Vite/Wrangler dev origins, and verify workflow syntax (`actionlint` / shellcheck on inline workflow scripts if available).

## Related

- [Wire unified just smoke and post-merge Chromium/real-relay CI](/quest/m2/ci-browser-relay-smoke.md) - wraps `sites/smoke.ts` against a private local `moq-relay`
- [Add transparent, control-free OBS Browser Source mode to moq.watch](/quest/m2/moq-watch-obs-source.md) - touches `sites/watch/wrangler.jsonc` and adds the `?obs=1` route
