# CI speed, 10-minute merges, and worth-it compute

## Goal

Enforce Vision update [`kixel-ai/quest#3220`](https://github.com/kixel-ai/quest/pull/3220) in `moq-dev/demos`: keep every `main` merge to **10 minutes tops** (targeting 1–3 minutes on a warm self-hosted merge queue and <5 minutes even on hosted runners), cut redundant/low-signal checks and smoke flakes, and move expensive proofs, cold Nix builds, heavy multi-peer media tests, large-budget fuzzers, and Miri into async `nightly` and `release-gate` workflows that block releases rather than `main` merges.

Non-goals:
- Refactoring `carla/`'s C++/pytest suite (it retires completely in [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md); here we simply path-scope it so non-CARLA diffs pay 0s).
- Changing `kixel-ai/dotfiles` runner groups or `quest-land.toml` from this repo (tracked as an external wait on `kixel-ai/dotfiles`).

## Plan

### Baseline audit (2027-01-02)

Measured across the last 50 `Check` runs on `main`, downloaded workflow logs (`53328794041` warm cache; `53272779782` Cargo cache miss), and 24 local Claude session transcripts for `demos`:

- **Wall-clock & failure rate on `main`:** avg **8.9m**, **21/50 (42%) > 10m**, max **21.4m**, **16/50 (32%) failed** (6 of the last 10 failures were `smoke` flakes in `sites` / `hang`; 2 were `boy-package`).
- **Warm 1-line `voice/` edit (`53328794041`, 7.2m wall / 14+ runner-min):**
  - `check` (416s): `177s` cold `nix develop` + `112s` Rust + `105s` all 9 JS packages + `103s` frozen CARLA + `84s` Rattle `snek prove --check` (`29 steps ran, 0 reused`) + `38s` offline Stage + `20s` duplicate `gpu-bridge` + `19s` `pack-smoke --consumer`.
  - `smoke` (292s): `91s` cold `nix develop .#smoke-ci` + `70s` duplicate `moq-boy` compile + `48s` `fleet-layout` + `28s` `hang` + `19s` `stage` + `17s` `sites` + `13s` `voice` + `10s` `gallery` + `5s` `boy`.
  - `smoke-hang-media` (129s): `51s` cold `nix develop .#smoke` + `63s` serial multi-peer SwiftShader tests.
- **Cargo cache-miss run (`53272779782`, 18.5m wall / 44+ runner-min):**
  - `check` (1083s): `actions/cache` had no `restore-keys:`, forcing `3m53s` clippy + `6m02s` test + `95s` `gpu-bridge` + `3m55s` redundant non-workspace `cargo build --features openh264 --bin moq-boy` (breaking workspace feature unification).
  - `boy-package` (817s / 13.6m; up to 897s / 15.0m in `53269526512`): uncached Nix release build (`8m10s`) + release test recompile (`4m12s`) on `main`.
  - `smoke` (626s): recompiled `moq-boy` a third time for `7m41s`.
- **Other measured waste:**
  - `.githooks/docs-only` rejects `/\/README\.md$/`, so `/quest-plan` PRs editing `quest/**/README.md` trigger full 15m CI + browser smokes (e.g., PR `#213`).
  - `release-js.yml` calls `just release-js` → `just ci release`, running all Rust, CARLA, Stage, and Rattle checks in the full devShell just to publish 5 npm packages.
  - `deploy-{gallery,hang,sites}.yml` trigger live Cloudflare Worker deploys on any edit under `shared/test/**`, even when none of the four imported smoke helpers (`chromium.ts`, `propagation.ts`, `smoke.ts`, and `servers.ts` via `smoke.ts`) changed.
  - `moq-dev/demos` (repo ID `1514359468`) has no `quest.toml` `[tests.*]` graph, no Kixel Quest merge queue (`quest-land.toml` / `ci-runner-groups.toml`), no `mbx` cache, and 0 rows in ClickHouse `v_workflow_jobs` / `v_sessions`.

### Settled architecture decisions

Decided 2027-01-02 (Maintainer via `/quest-plan` + `kixel-ai/quest#3220`, refined by Orchestrator with advice review):
- ✅ **Per-crate Rattle `snek prove --check` on `gate` + uncached `--no-cache` on `nightly`/`release-gate`:** Keep `snek prove --check <crate>` path-scoped to `rattle/<crate>/` + `snek.toml` on `gate` (0s on non-Rattle diffs, ~25–55s on single-crate edits, fixing the `~/.cache/snek` cache omission that caused `0 reused`), and run true uncached `snek prove --check --no-cache` across all crates in `nightly`/`release-gate` (rejected: `snek fetch` + `snek upload --check` alone on `gate`, because `snek fetch` proves nothing and `m5` retires Rust so `snek prove` becomes the primary compiler; rejected: `--recheck` for uncached nightly runs because `--recheck` still reuses step cache).
- ✅ **Path-scoped fast per-demo smokes on `gate` + `hang-test-media` on `nightly`/`release-gate`:** Keep the 7 fast smokes (`boy`, `voice`, `sites`, `gallery`, `hang`, `fleet-layout`, `stage`) path-scoped on `gate` (5–28s each once `fleet-layout` is trimmed and `sites`/`hang` flakes are fixed, sharing one dev-dependency-unified `--all-targets` `moq-boy` build via `quest.toml` setup/`after`/`outputs`), and move heavy 129s multi-peer `hang-test-media` to `nightly`/`release-gate` without adding a redundant monolithic `just smoke` task (since `quest test --tier nightly --all` already includes every `gate` task). Rejected: dropping all browser smokes from `main` (`boy`, `voice`, `fleet`, `stage` have no deploy smoke, and deploy smokes run post-merge).
- ✅ **Run expensive Nix package builds (`.#moq-boy`, `.#fleet-headless`, `.#stage-headless`), `hang-test-media`, uncached `snek prove --check --no-cache`, `fuzz-wire`, and `gpu-bridge-miri` in `nightly` and `release-gate` (blocking releases, never `main` merges), while keeping fast high-signal checks (`check-pack-consumer` 19s, `stage-differential` <5s) path-scoped on `gate` (rejected: keeping slow Nix/media/proof jobs on `main` post-merge or in the `main` queue, which violates the 10-minute ceiling and worth-it compute rule in `kixel-ai/quest#3220`).**
- ✅ **Split work into 5 quests:** land urgent `check.yml` / `.githooks/docs-only` / `release-js` hotfixes immediately (`[S]`), build the `quest.toml` task graph (`[M]`), trim/deflake smokes and slow DOM tests in parallel (`[S]`), wire async `nightly` + `release-gate` (`[S]`), and cut over to Kixel Quest's self-hosted merge queue once `kixel-ai/dotfiles` onboards `moq-dev/demos` (`[S]`).
