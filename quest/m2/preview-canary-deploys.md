# [S] Restore preview-URL canary deploys for hang.live and moq.pub/moq.watch

## Goal

Deploy `hang.live` and `moq.pub`/`moq.watch` through Cloudflare Workers Versions (`wrangler versions upload` -> live Playwright smoke against each version's preview URL -> `wrangler versions deploy` to 100%, aborting with zero live traffic impact on failure), and delete the stale `just ship` and `hang/scripts/` references left behind from the archived `hang.live` repo.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Gate production Workers deployments (`deploy-hang.yml` and `deploy-sites.yml`) on a live preview-URL Playwright smoke before promoting 100% traffic, with zero manual release ceremony and instant rollback via `wrangler versions deploy` to the previous version (rejected: keeping blind `wrangler deploy --env live` with no pre-traffic verification; adding manual approval gates).

Implementation guidance:
- **`hang.live` canary deploy (`.github/workflows/deploy-hang.yml`, `hang/app/wrangler.jsonc`):**
  - Keep `"preview_urls": true` in `hang/app/wrangler.jsonc`.
  - Replace the direct `wrangler deploy --env live` step in `.github/workflows/deploy-hang.yml` with a staged Workers Versions flow:
    1. Upload the built Worker + assets with `wrangler versions upload --env live` (parsing the uploaded version ID and preview URL cleanly from Wrangler's output/JSON).
    2. Enter `nix develop .#smoke` and run `bun run --cwd hang/app smoke <preview-url> hang/app/dist/index.html` so two headless Chromium tabs prove live room join, token signing, WebGL2 rendering, and exact-build asset delivery against `cdn.kixel.ai` before any user sees the version.
    3. Promote the verified version to 100% via `wrangler versions deploy <version-id>@100% --env live --yes`. If the smoke fails, exit non-zero without promoting so live `hang.live` stays untouched.
  - Keep `just hang-deploy` consistent or clearly documented as a manual escape hatch alongside `wrangler versions deploy` rollback.
- **`moq.pub` & `moq.watch` preview-URL smoke (`.github/workflows/deploy-sites.yml`, `sites/{pub,watch}/wrangler.jsonc`):**
  - Enable `"preview_urls": true` on `sites/pub/wrangler.jsonc` and `sites/watch/wrangler.jsonc` (and verify Wrangler config/routes remain clean).
  - Add a lightweight Playwright preview smoke script (e.g., `sites/smoke.ts`, runnable locally or against two preview URLs) that opens `moq.pub` and `moq.watch` (and `?obs=1` if present), verifies zero console/page errors, same-origin `/assets/` worklet serving, `X-Robots-Tag: noindex` on staging, and a live publish/watch path against the preview deployment (or a non-destructive read/playback check when live try-API credentials are absent).
  - Update `.github/workflows/deploy-sites.yml` to `wrangler versions upload` -> run the preview smoke against both preview URLs -> `wrangler versions deploy` to 100% for both `staging` and `live`.
- **Clean up stale `just ship` / `hang/scripts/` references:**
  - Remove obsolete `just ship` comments in `hang/app/wrangler.jsonc:10,39`, `hang/app/index.html:39`, and `hang/app/test/smoke.ts:20` (replacing them with accurate descriptions of the workflow's preview-URL version smoke), and remove the dead `scripts/` entry from `hang/README.md:14`.
- **Verification:** Run `just ci`, `just hang-smoke`, and the new `sites` preview smoke locally, and verify workflow syntax (`actionlint` / shellcheck on inline workflow scripts if available).

## Related

- [Wire unified just smoke and post-merge Chromium/real-relay CI](/quest/m2/ci-browser-relay-smoke.md) - shares the `.#smoke` Chromium harness and `sites` smoke script
- [Add transparent, control-free OBS Browser Source mode to moq.watch](/quest/m2/moq-watch-obs-source.md) - touches `sites/watch/wrangler.jsonc` and adds the `?obs=1` route
