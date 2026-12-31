# [S] Harden release gating, published-moq invariants, and test harness

## Goal

Close the fail-open gaps in `shared/release.ts`, `shared/invariants/published.ts`, `biome.jsonc` / `no-raw-timers.grit`, `.github/workflows/release-js.yml`, `.githooks/docs-only`, and `shared/test/` / `shared/python/` helpers so broken npm publishes, unpinned `moq` overrides, raw timer leaks, macOS script failures, and wedged smokes fail closed mechanically.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Fail `preflight()` in `shared/release.ts` whenever a package without sibling `@moq/demo-*` dependencies (such as `@moq/demo-ui`) has `old === version` and `published !== integrity`, rather than logging `::warning::` and publishing dependents tested against the unbumped local tarball (rejected: keeping warn-and-skip, which can ship broken npm dependents against stale `@moq/demo-ui`).
- ✅ Keep the single source of truth for publishable packages in `shared/package.ts` (`discover()`) instead of repeating a 5-package list/count across `release.ts`, `pack-smoke.ts`, and docs-only checks (rejected: maintaining hardcoded package arrays in 5 files).

Settled decisions (2026-12-31, maintainer `/quest-plan` context audit):
- ✅ Convert prose rules in `AGENTS.md` into mechanical checks in `biome.jsonc` and `shared/invariants/` (default-deny raw timers across `**/*.{ts,tsx}`, plain `*.test.ts` isolation guard, `AGENTS.md` ↔ `CLAUDE.md` sibling guard, and `@moq/demo-*` `testEmbedContract` coverage guard) and delete the temporary `JS tests & timers` prose bullet from `AGENTS.md` once landed (rejected: maintaining a manual `biome.jsonc` allowlist and prose reminders that agents repeatedly forget).

Implementation guidance:
- **Release & packaging (`shared/release.ts`, `shared/package.ts`, `shared/pack-smoke.ts`, `.github/workflows/release-js.yml`, `.github/workflows/check.yml`, `justfile`):**
  - In `shared/release.ts:74-78`, fail closed if `old === version && published !== integrity` for any package that has no sibling `@moq/demo-*` dependency (or when any dependent being published relies on an unbumped changed sibling); skip `waitForVersion` (`release.ts:248`) when `@moq/demo-ui` was not published in this run so we don't pay an unconditional 5 s sleep.
  - Export `discover()` from `shared/package.ts` and reuse it in `shared/release.ts` and `shared/pack-smoke.ts` (removing the hardcoded `packages.length === 5` assertion); guard `pkg.sideEffects` in `shared/package.ts:55` when boolean/undefined; tighten `checkWorker` (`package.ts:81-83,116-123`) so local bindings/property keys named `window`/`document` aren't misflagged as browser globals.
  - Avoid packing all 5 tarballs twice in `.github/workflows/check.yml:89-90` and `justfile:127-129` by reusing `--tarballs`.
  - Update `.github/workflows/release-js.yml:8-22,60` to include `LICENSE-MIT`, `LICENSE-APACHE`, `shared/test/consumer/**`, `flake.nix`, and `flake.lock` in `on.push.paths`, and drop `--depth=1` from the `git fetch` on the full clone.
- **Repository invariants (`shared/invariants/`, `biome.jsonc`, `AGENTS.md`):**
  - In `published.ts`, also reject: npm `git+`/`github:`/URL specs and Bun `patchedDependencies`; Cargo `git = "..."` dependencies/patches, `.cargo/config.toml` `paths = [...]`, and vendored local crates whose names match published `moq-dev/moq` crates (exempting this repository's own workspace members such as `moq-boy`, `moq-world`, `moq-pointcloud`, `moq-stage-godot`, `moq-fleet-worker`, and `moq-demos-common`); and PyPI non-published `moq` specs in `pyproject.toml`.
  - Flip the `@moq/clock` enforcement override in `biome.jsonc:103-141` from a manual allowlist to **default-deny across `**/*.{ts,tsx}`** with explicit exclusions (`!**/*.test.*`, `!**/*.browser.ts`, `!**/smoke*.ts`, `!**/local-smoke.ts`, `!**/remote-smoke.ts`, `!fleet/web/{latency,layout}.ts`, `!fleet/web/test/**`, `!shared/test/{servers,smoke,propagation}.ts`, `!hang/app/src/**/*.tsx`, `!hang/app/test/**`, `!carla/web/**`) so any new timed code is covered automatically. Because Biome overrides replace `noRestrictedGlobals.deniedGlobals` per matching block, also include the timer globals in the `hang/app/worker/**/*.ts` and `hang/app/src/protocol.ts` overrides (`biome.jsonc:145-209`) so bare timers cannot bypass them; remove the duplicate `hang/app/src/room/**/*.ts` `noRestrictedGlobals` override (`biome.jsonc:85-97`); extend `no-raw-timers.grit` / `noRestrictedGlobals` to block `Bun.sleep`, `Bun.sleepSync`, `Bun.nanoseconds`, `node:timers`/`node:timers/promises`/`node:perf_hooks`, `global.*`, and `globalThis.AbortSignal.timeout`; and add `hang/app/worker/room.ts`, `hang/app/src/protocol.ts`, and an arbitrary new `*.ts` path to `locked` in `shared/invariants/clock.test.ts` to prove all three refuse bare timers.
  - Add mechanical repo-hygiene checks in `biome.jsonc` / `shared/invariants/` (run by `just check-invariants`):
    - Refuse `mock.module`, `test-dom` imports, `GlobalRegistrator`, and `customElements.define` in plain `*.test.ts{,x}` files (requiring `*.isolated.test.ts{,x}` or `*.dom.test.ts{,x}`), with a clear diagnostic naming the suffix to use.
    - Require every `AGENTS.md` in the repository to have a sibling `CLAUDE.md` containing `@AGENTS.md` so Claude Code never silently drops scoped guides.
    - Require every `@moq/demo-*` embed workspace package (excluding `@moq/demo-ui`) to ship a `src/contract.isolated.test.ts` calling `testEmbedContract`.
  - Once the default-deny timer lint and test-isolation guard are enforced in `just ci`, delete the temporary `JS tests & timers` bullet from root `AGENTS.md`.
- **Hooks, shell helpers & smoke harness (`.githooks/docs-only`, `shared/upload-version.sh`, `shared/python/venv.sh`, `shared/jobs.sh`, `shared/test/`):**
  - Tighten `.githooks/docs-only:11` so non-Markdown files (`.ts`, `.json`, `.sh`) under `docs/` or `quest/` are not treated as docs-only; add `shellcheck` coverage in `just check` for `shared/build.sh`, `shared/jobs.sh`, `.githooks/{pre-push,docs-only,pre-push.test.sh}`, `sites/build.sh`, `stage/run/*.sh`, and `stage/systemd/install-user-service.sh`.
  - Fix `shared/upload-version.sh:12-14` (`jq` non-empty string check `(.version_id | type == "string" and length > 0)`).
  - Replace GNU-only `mv -T` in `shared/python/venv.sh:57` with portable `mv -f --`.
  - Fix `shared/test/servers.ts:20-21,55-58` (await `udp` `"close"` in `freePort()`, add `SIGKILL` escalation on `listen().close()`) and `shared/test/smoke.ts:154-186` (bound teardown wait after `DEADLINE` so a wedged child cannot hang CI for 30 min); restrict `shared/test/propagation.ts:20-35` to `GET`/`HEAD` requests (never replay `POST`/`PUT`/`DELETE` or stall API 404s); deduplicate `Smoke.step()` / propagation loops in `sites/smoke.ts` and `hang/app/test/smoke.ts`.
- **Tests:** Add unit tests for the new `published.ts` bypass checks, default-deny clock coverage, test-isolation / `CLAUDE.md`-sibling / embed-contract-presence guards, `release.ts` unbumped `@moq/demo-ui` rejection & `waitForVersion` skip, `upload-version.test.sh` empty-string rejection, `docs-only` non-Markdown rejection, and `servers.ts`/`propagation.ts`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `just smoke` (since `shared/test/` smoke harness helpers change).

## Related

- [Harden EmbedElement, ControlPublisher, and shared/ui helpers](/quest/m2/harden-embed-and-control-ui.md) - sibling `@moq/demo-ui` package fixes
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - separately moves `shared/python/*.sh` checks out of `carla-sim-check`
