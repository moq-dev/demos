# [XS] Fix Hang media test flake, deploy-hang dispatch, Python venv stamp, and Voice package hygiene

## Goal

Close the small reliability and hygiene gaps surfaced across the 2026-12-28/29 PR wave: eliminate the animation-frame race in `hang/app/test/media.browser.ts` ([#59](https://github.com/moq-dev/demos/issues/59)), restore manual `workflow_dispatch` on `.github/workflows/deploy-hang.yml`, include `--python` and `--extra` options in `shared/python/venv.sh`'s `.moq-venv.stamp`, add `"sideEffects"` to `voice/package.json` and simplify `voice/src/element.ts`'s `token-url` parser, and root-cause the intermittent parallel `just ci` `NotFound` noise reported in [PR #49](https://github.com/moq-dev/demos/pull/49).

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` audit of 2026-12-28/29 PRs):
- ✅ Bundle these five small independent hygiene/flake fixes into one `[XS]` quest rather than spawning five tiny PRs or leaving them unowned (rejected: splitting each into its own quest; leaving #59 and the venv stamp / voice sideEffects bugs unaddressed).

Implementation guidance:
- **Hang media test flake ([#59](https://github.com/moq-dev/demos/issues/59)):**
  - In `hang/app/test/media.browser.ts`, read the Retry, Mute, and chat bounding rectangles inside a single synchronous `page.evaluate(...)` call so the animating tile entry cannot shift positions between separate Playwright IPC calls and report false overlap. Keep both clearance assertions and the subsequent recovery check, and run `just hang-test-media`.
- **Manual Hang deploy trigger ([PR #44](https://github.com/moq-dev/demos/pull/44)):**
  - Add `workflow_dispatch:` to `.github/workflows/deploy-hang.yml` (matching `.github/workflows/deploy-sites.yml`) so `hang.live` can be manually redeployed after Cloudflare transients or secret rotations.
- **`shared/python/venv.sh` stamp inputs ([PR #58](https://github.com/moq-dev/demos/pull/58)):**
  - Include both the requested `--python` version and normalized, sorted `--extra`/`--extras` names alongside `pyproject.toml` when hashing `.moq-venv.stamp` (e.g., store the metadata lines or hash `pyproject.toml` + `python` + sorted `extras`, while keeping `python.sh` verifying the `pyproject.toml` portion so `python.sh` needs no flag knowledge—or write a two-line stamp with `pyproject` digest on line 1 and `python`/`extras` spec on line 2 so `venv.sh` re-runs cleanly and `python.sh` verifies line 1 against `pyproject.toml`). Update `shared/python/python.test.sh` to verify switching `--python` or `--extra` updates the stamp cleanly, and run `just carla-sim-check`.
- **Voice package metadata & `token-url` cleanup ([PR #47](https://github.com/moq-dev/demos/pull/47), [PR #49](https://github.com/moq-dev/demos/pull/49)):**
  - Add explicit `"sideEffects"` to `voice/package.json` (covering `./src/index.ts`, `./src/element.ts`, `./src/cat.ts`, and CSS files, matching `boy/web`, `carla/web`, `world/web`, and `pointcloud/web` from [PR #41](https://github.com/moq-dev/demos/pull/41)).
  - Simplify `voice/src/element.ts:82-94` into a single `token-url` parser that calls `parseSameOriginUrl` once per attribute change, and remove the production `window.location.origin === "null"` special-case by giving the DOM test a valid `https://` document URL (`happy-dom` / `<base>` or `window.happyDOM.setURL(...)`).
- **Parallel `just ci` `NotFound` flake check ([PR #49](https://github.com/moq-dev/demos/pull/49), [PR #55](https://github.com/moq-dev/demos/pull/55)):**
  - Inspect `boy/web` and `hang/app` non-isolated `*.test.ts` suites for leaked async catalog/origin tasks or shared-runtime global mutations after [PR #55](https://github.com/moq-dev/demos/pull/55) removed global `--isolate`, fix or isolate any culprit test, and verify repeated `just ci` runs exit 0 cleanly.

## Closes

- [#59](https://github.com/moq-dev/demos/issues/59)

## Related

- [Build MuJoCo robotics stage producer with 3DGS bay, teleop, and live camera feed](/quest/m3/stage/mujoco.md) - uses `shared/python/venv.sh --extra video`
- [moq-dev/moq.dev#447](https://github.com/moq-dev/moq.dev/issues/447) - downstream consumer of `@moq/demo-voice`
