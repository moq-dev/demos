# [XS] Fix Hang media test flake, deploy-hang dispatch, and Voice package hygiene

## Goal

Close the small reliability and hygiene gaps surfaced across the 2026-12-28/29 PR wave: eliminate the animation-frame race in `hang/app/test/media.browser.ts` ([#59](https://github.com/moq-dev/demos/issues/59)), make `just check` / `just check-js` / `just build` fail fast before launching parallel jobs on fresh worktrees missing `node_modules`, restore manual `workflow_dispatch` on `.github/workflows/deploy-hang.yml`, add `"sideEffects"` to `voice/package.json` and simplify `voice/src/element.ts`'s `token-url` parser, and root-cause the intermittent parallel `just ci` `NotFound` noise reported in [PR #49](https://github.com/moq-dev/demos/pull/49).

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` audit of 2026-12-28/29 PRs):
- ✅ Bundle these small independent hygiene/flake fixes into one `[XS]` quest rather than spawning tiny separate PRs or leaving them unowned (rejected: splitting each into its own quest; leaving #59 and the `voice` `sideEffects` gap unaddressed). Note: dropped an earlier idea to record `--python`/`--extra` in `shared/python/venv.sh`'s `.moq-venv.stamp` because `venv.sh` always deletes the stamp and reinstalls while `python.sh` takes no flag arguments, leaving no consumer for extra stamp fields.

Implementation guidance:
- **Hang media test flake ([#59](https://github.com/moq-dev/demos/issues/59)):**
  - In `hang/app/test/media.browser.ts`, read the Retry, Mute, and chat bounding rectangles inside a single synchronous `page.evaluate(...)` call so the animating tile entry cannot shift positions between separate Playwright IPC calls and report false overlap. Keep both clearance assertions and the subsequent recovery check, and run `just hang-test-media`.
- **Fail-fast JS dependency check in `justfile` (hit by PRs #68 and #71):**
  - Add a lightweight helper check verifying `node_modules/.bin/tsc` and `node_modules/.bin/biome` exist (failing immediately with `"missing JS dependencies; run 'just install'"`) and invoke it at the top of `just check` (before `shared/jobs.sh` launches parallel Rust, CARLA, and JS jobs, since `finish_jobs` drains all started jobs even on error) as well as at the top of `just check-js` and `just build` when run directly.
- **Manual Hang deploy trigger ([PR #44](https://github.com/moq-dev/demos/pull/44)):**
  - Add `workflow_dispatch:` to `.github/workflows/deploy-hang.yml` (matching `.github/workflows/deploy-sites.yml`) so `hang.live` can be manually redeployed after Cloudflare transients or secret rotations.
- **Voice package metadata & `token-url` cleanup ([PR #47](https://github.com/moq-dev/demos/pull/47), [PR #49](https://github.com/moq-dev/demos/pull/49)):**
  - Add explicit `"sideEffects"` to `voice/package.json` (covering `./src/index.ts`, `./src/element.ts`, `./src/cat.ts`, and CSS files, matching `boy/web`, `carla/web`, `world/web`, and `pointcloud/web` from [PR #41](https://github.com/moq-dev/demos/pull/41)).
  - Simplify `voice/src/element.ts:82-94` into a single `token-url` parser that calls `parseSameOriginUrl` once per attribute change, and remove the production `window.location.origin === "null"` special-case by giving the DOM test a valid `https://` document URL (`happy-dom` / `<base>` or `window.happyDOM.setURL(...)`).
- **Parallel `just ci` `NotFound` flake check ([PR #49](https://github.com/moq-dev/demos/pull/49), [PR #55](https://github.com/moq-dev/demos/pull/55)):**
  - Inspect `boy/web` and `hang/app` non-isolated `*.test.ts` suites for leaked async catalog/origin tasks or shared-runtime global mutations after [PR #55](https://github.com/moq-dev/demos/pull/55) removed global `--isolate`, fix or isolate any culprit test, and verify repeated `just ci` runs exit 0 cleanly.

## Closes

- [#59](https://github.com/moq-dev/demos/issues/59)

## Related

- [moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447) - downstream consumer of `@moq/demo-voice`
