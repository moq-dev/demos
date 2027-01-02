# [S] Harden CI quest checks, npm release semver guards, pre-push hooks, and invariants

## Goal

Close the mechanical verification gaps in CI, git hooks, npm release preflight, packaging AST checks, and repo invariants—ensuring `quest check` runs on mixed code+quest pushes, reversing PR `#187`'s unsafe skip of dependents on breaking 0.x bumps in `shared/release.ts`, tightening `checkWorker()` / `pack-smoke.ts` / `published.ts` / `hygiene.ts`, and fixing `justfile` / `flake.nix` tooling drift.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` post-`#176` PR audit):
- ✅ Reverse PR `#187`'s `onlyRangesMoved()` behavior (`shared/release.ts:103-117`, `shared/release.test.ts:74-78`) for semver-incompatible bumps: allow skipping an unbumped dependent **only** when `Bun.semver.satisfies(versions.get(name), range)` holds, so a 0.x minor bump (`0.2.0` → `0.3.0`) or major bump (`^0.9.0` → `^1.0.0`) forces bumping dependents and never ships duplicate `@moq/demo-ui` trees to consumers (rejected: keeping `#187`'s range-only skip that breaks `instanceof EmbedElement` / singleton `@moq/net` on breaking sibling bumps).
- ✅ Keep `wrangler triggers deploy` ahead of preview-URL creation in `deploy-{gallery,sites,hang}.yml` (required to bootstrap `preview_urls` for new/changed Workers; if custom routes ever change with code, run triggers again after promotion) and keep `just stage-differential` out of default `just ci` / `check.yml` per PR `#176`'s maintainer decision (rejected: breaking Worker preview bootstrapping; re-adding `stage-differential` to `just ci`).

Implementation guidance:
- **Close `quest check` & pre-push blind spots (`.github/workflows/check.yml`, `justfile`, `.githooks/pre-push`):**
  - Run `quest check` on mixed code+quest pushes in `.github/workflows/check.yml` (remove `if: needs.changes.outputs.code == 'false'` on the `quest` job or invoke `quest check` when `quest/**` changes) and run `quest check` inside `just check` whenever `quest` is on `$PATH`.
  - In `.githooks/pre-push:47-50`: on docs-only pushes when `quest` is not on `$PATH`, fall back to `nix develop --command quest check` instead of silently exiting `0`.
  - Record `<sha> <mode>` in `.git/ci-passed-head` (`justfile:99-118`, `.githooks/pre-push:23-39`) so pushes touching embed packaging require a `consumer` stamp rather than waving through an `offline` stamp.
  - Strengthen `in_dev_shell()` (`.githooks/pre-push:58-63`) to check a repo-specific env marker or full dev-shell toolset (`ruff`, `pyright`, `shellcheck`, `snek`) so another repo's Nix shell cannot misfire. Update `.githooks/pre-push.test.sh` to cover all three fixes.
- **Fix `shared/release.ts`, `shared/package.ts`, `shared/pack-smoke.ts`, and `release-js.yml`:**
  - In `shared/release.ts:103-117`: require `Bun.semver.satisfies(versions.get(name), range)` inside `onlyRangesMoved()` (updating `shared/release.test.ts:74-78` to prove incompatible bumps like `^0.2.0` → `^0.3.0` and `^0.9.0` → `^1.0.0` fail closed instead of skipping, and updating `README.md:72` so the documented skip rule states the semver-compatibility requirement); verify packed sibling semver satisfaction in `shared/pack-smoke.ts` before applying `overrides` (`pack-smoke.ts:57`).
  - Skip `checkDependencies()` in `publishAll()` (`shared/release.ts:264-273`) for packages not in `publish`; in `baseline()` (`shared/release.ts:183-187`), emit an actionable `git fetch origin release` hint when `origin/release` is missing in a dry run instead of a raw integrity-mismatch error.
  - Add `timeout-minutes: 30` and root `tsconfig.json` to `.github/workflows/release-js.yml:10-39`.
  - Tighten `shared/package.ts:188-216, 244` (`checkWorker`): also catch computed `MemberExpression` on `__workerGlobalObject__`, remaining DOM globals (`localStorage`, `sessionStorage`, `customElements`, `ResizeObserver`, `IntersectionObserver`), all `@moq/demo-*` browser packages, and Vite `?url`/`?worker`/`?sharedworker` imports; extend `shared/pack-smoke.ts:84` to scan `node_modules/@moq/demo-*/**/*.d.ts` (including `worker/**/*.d.ts`).
- **Close invariant & tooling gaps (`shared/invariants/`, `shared/release.test.ts`, `justfile`, `flake.nix`):**
  - Expand `shared/invariants/published.ts:109-110, 233` to catch `hang-*`, `kio`, `web-transport-*`, and `qmux` vendored crates plus `requirements*.txt` files (with negative tests in `published.test.ts`).
  - Extend `shared/invariants/hygiene.ts` to verify every workspace containing `*.isolated.test.*` invokes `--isolate` on them in its `package.json` `test` script and flag orphan `CLAUDE.md` files without a sibling `AGENTS.md`.
  - Scope `shared/release.test.ts:32`'s `spyOn(console, "log")` to `beforeEach`/`afterEach` (or mark isolated) so it stops silencing `console.log` inside `shared/package.test.ts`.
  - Add `ruff format` to `just fix` (`justfile:121-125`), move `stage-godot`'s hardcoded nixpkgs Godot rev (`justfile:474`) into `flake.nix`, and standardize `--accept-flake-config` across `justfile`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `DRY_RUN=true just release-js`, and `quest check`.

## Related

- [Parallelize local just check, just ci, npm packaging, and smoke helpers](/quest/m2/local-check-and-pack-parallelism.md) - sibling `justfile` and `shared/pack-smoke.ts` speed quest
- [Eliminate redundant Nix evals, split check/smoke CI caches, and serial npm view spawns](/quest/m2/ci-workflows-and-release-speed.md) - sibling `.github/workflows/` and `shared/release.ts` speed quest
- [Restore Quest reference and update verification triggers in AGENTS.md](/quest/m2/restore-quest-agents-reference.md) - updates `AGENTS.md` triggers alongside these mechanical checks
