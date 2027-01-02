# [M] Parallelize local just check, just ci, npm packaging, and smoke helpers

## Goal

Eliminate artificial serial barriers and duplicate work in `shared/jobs.sh`, `justfile`, `shared/package.ts`, `shared/pack-smoke.ts`, and local smoke scripts—replacing hardcoded `JOBS=5` / `js=2` nested sub-pool throttling with a single host-safe bounded unified FIFO job pool, overlapping `just build` with non-JS checks, parallelizing `snek rs emit`, `hang/app` tests, 5-package `pack()`, and consumer validation without nested `nix develop .#web`, and removing smoke polling crutches—verified by `>= 5` alternating A/B trials via `quest gate`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Use a **bounded** unified job pool (not unbounded `nproc`) respecting `JOBS` override and host task/SwiftShader limits so large shared hosts never exhaust task limits or starve browser smokes (rejected: unbounded `JOBS=$(nproc)`).
- ✅ Split local `just`/packaging/smoke speedups from `.github/workflows/` + `shared/release.ts` ([`ci-workflows-and-release-speed.md`](/quest/m2/ci-workflows-and-release-speed.md)) so local developer/CI-script gains land immediately without workflow-change review gates, and focus on parallelism + removing duplicate work first (dropping speculative `tsc -b` exploration).

Physical budget & baseline:
- **Nested sub-pool choke (`shared/jobs.sh:4`, `justfile:22-33, 190-204`):** `JOBS=${JOBS:-5}` leaves 70–90% of cores idle on 16–64 core hosts, and `just check` statically carves `carla=2`, `js=2`—throttling `just check-js`'s 25 sub-jobs to 2 slots even after `invariants`, `rattle`, `fleet`, `stage`, and `carla` finish in seconds.
- **Serial `just ci` / `check-rattle` / `check-rs` / `hang/app` (`justfile:99-118, 149-180`, `hang/app/package.json:7`, `gallery/package.json:9`):** `just ci` runs `check` → `build` (8 Vite builds) → `check-pack` strictly serially even though `build` has no Rust/CARLA/Python dependency; `check-rattle` duplicates `published.ts` and runs `snek rs emit` serially across crates; `check-rs` runs `gpu-bridge-check` (independent `target/`) and `fleet-bridge-check` serially after root Cargo; `hang/app` chains 5 serial `bun test` invocations; `gallery` passes `--isolate` to pure non-DOM `demos.test.ts`.
- **100% serial packaging & nested Nix (`shared/package.ts:56-79, 334-335`, `shared/pack-smoke.ts:19-39, 87-116`, `flake.nix:138`):** `pack()` runs 5 serial `build:pkg` + `npm pack` pipelines; `pack-smoke.ts` re-runs `publint` serially right after `build:pkg` ran it, runs 3 sequential `tsc` calls overwriting the same `tsconfig.json` followed serially by `vite build`, `bun build`, `bun run.ts`, and `wrangler deploy --dry-run`—spawning a **nested `nix develop .#web`** (`5–15 s` flake re-eval) inside an active devShell.
- **Smoke polling crutches (`shared/test/servers.ts:7`, `sites/smoke.ts:127-138, 154-164`, `gallery/local-smoke.ts:55`):** `freePort()` has an unbounded `for (;;)` loop; `sites/smoke.ts` allocates a new `OffscreenCanvas(32, 18)` + `data.join()` (`2,304`-element string) every `100 ms` and runs 4 OBS `HEAD` checks serially; `gallery/local-smoke.ts` sleeps a hardcoded `Bun.sleep(500)`.

Implementation guidance:
- Replace static nested `JOBS` partitioning with a single shared FIFO semaphore/job pool in `shared/jobs.sh` + `justfile` with a host-safe default cap (e.g. `min(nproc, 12)`, honoring `JOBS` env override and keeping `_smoke-pool`'s thread/SwiftShader safety intact). **Only leaf commands may acquire a pool slot** (group recipes such as `just check` calling `just check-js` must dispatch leaves rather than holding a parent slot while children wait, preventing `JOBS=1` deadlocks); add a `JOBS=1 just check` regression check.
- Parallelize `snek rs emit` across crates in `check-rattle`, drop duplicate `published.ts` when invoked from `just check`, promote `gpu-bridge-check` and `fleet-bridge-check` to peer jobs in `just check`, overlap `just build` with non-JS checks in `just ci`, run `hang/app`'s 5 test buckets concurrently, isolate only `*.isolated.test.*` in `gallery`, and stop `gallery/src/demos.test.ts:57` from running a duplicate full Vite production `build()` inside `bun test` (have the real `just build` emit a module-ID manifest and verify it after `just build`).
- Parallelize `shared/package.ts:pack()` with `Promise.all`; in `shared/pack-smoke.ts`, skip redundant `publint` on tarballs just verified by `build:pkg` (keeping tarball `publint` for `--tarballs DIR`), run the 3 consumer `tsc` checks (distinct tsconfig filenames) + `vite build` + `bun build` + `wrangler --dry-run` concurrently, and expose `wrangler` in the default devShell (or resolve once) to eliminate nested `nix develop .#web`.
- Cap `freePort()` retries (`shared/test/servers.ts`), reuse one `OffscreenCanvas` + byte diff and parallelize OBS `HEAD` checks in `sites/smoke.ts`, and replace `Bun.sleep(500)` in `gallery/local-smoke.ts` with a real state/announcement barrier.
- **Measurement & hillclimb gate:** Run `>= 5` alternating A/B trials via `quest gate` measuring wall-clock median & range of `just check`, `just ci`, and `just check-pack-consumer` (with identical warm caches and zero skipped checks). Keep only measured gains; revert anything inside noise.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, `just sites-smoke`, and `just gallery-smoke`.

## Related

- [Eliminate redundant Nix evals, split CI caches, and serial npm view spawns in workflows and release](/quest/m2/ci-workflows-and-release-speed.md) - sibling GitHub Actions & release-script speed quest
