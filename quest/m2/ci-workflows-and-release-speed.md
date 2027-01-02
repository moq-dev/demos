# [S] Eliminate redundant Nix evals, split CI caches, and serial npm view spawns in workflows and release

## Goal

Remove repeated `nix develop` evaluations in GitHub Actions deploy and smoke workflows, unify split/missing Cargo, Bun, and npm caches across `check.yml` and `release-js.yml`, and replace serial synchronous `npm view` CLI subprocesses in `shared/release.ts` with parallel registry HTTP fetches.

## Plan

Physical budget & baseline:
- **Repeated Nix shell evaluations (`.github/workflows/deploy-{sites,gallery,hang}.yml`, `.github/workflows/check.yml:132`):** `deploy-sites.yml:55-103` spawns **5 separate `nix develop .#web`** evaluations (and serial `pub`/`watch` uploads) per deploy (`15–40 s` of pure Nix eval), with the same `3–4×` pattern in `deploy-gallery.yml` and `deploy-hang.yml`; `check.yml:132` enters `nix develop` and then `just _smoke-suite` nests `nix develop .#smoke` (double flake eval). Target: **1 Nix env setup per job** (exporting `nix print-dev-env` once into `$GITHUB_PATH`/`$GITHUB_ENV`, or consolidating steps) and parallel `pub`/`watch` uploads.
- **Split / missing CI caches (`.github/workflows/check.yml:79, 87, 125`, `.github/workflows/release-js.yml:40-78`):** `check.yml` splits Cargo caches (`cargo-...` vs `cargo-smoke-...`, compiling Rust deps twice on cold cache) and omits `~/.npm` caching for `just ci consumer` (`15–45 s` uncached npm install); `release-js.yml` has **zero** Cargo or Bun caches, cold-compiling the entire Rust workspace + `shared/gpu-bridge` on every release. Target: unified Cargo cache key (or artifact handoff for `moq-boy`), shared Bun + `~/.npm` (`--prefer-offline`) caches across `check.yml` and `release-js.yml`.
- **Serial `npm view` subprocesses (`shared/release.ts:193-210`):** `view()` spawns `execFileSync("npm", ["view", ...])` (`300–600 ms` Node+npm startup each) sequentially across every package and `@moq/*` dependency during `preflight` and `settle()`. Target: parallel `fetch("https://registry.npmjs.org/...")` requests (~5–10× faster preflight/settle polling).

Implementation guidance:
- Consolidate Nix shell setup in `deploy-{sites,gallery,hang}.yml` and `check.yml:smoke` so each job evaluates its flake env once, and parallelize `moq.pub` + `moq.watch` uploads in `deploy-sites.yml`.
- Unify Cargo cache keys across `check`, `smoke`, and `release-js` (or pass the built `moq-boy` binary artifact from `check` to `smoke`), add Bun cache to `release-js.yml`, and cache `~/.npm` (passing `--prefer-offline` in `shared/pack-smoke.ts` consumer install).
- Replace `execFileSync("npm", ["view", ...])` in `shared/release.ts` with parallel HTTP `fetch()` against `https://registry.npmjs.org/<pkg>` (preserving exact version/dist-tag checks and `shared/release.test.ts` coverage).
- **Measurement & hillclimb gate:** Compare before/after `DRY_RUN=true just release-js` preflight timing (≥5 trials) and record post-merge GitHub Actions job wall-clock deltas for `check.yml`, `deploy-*.yml`, and `release-js.yml`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `DRY_RUN=true just release-js` (plus `actionlint` if available).

## Related

- [Parallelize local just check, just ci, npm packaging, and smoke helpers](/quest/m2/local-check-and-pack-parallelism.md) - sibling local check/pack parallelism quest
