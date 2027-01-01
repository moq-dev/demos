# [S] Scope boy-package CI, fail-closed release preflight, and simplify invariant checks

## Goal

Eliminate the 11-minute uncached `boy-package` CI tax on unrelated pushes ([#171](https://github.com/moq-dev/demos/pull/171)), close the silent-skip release preflight footgun ([#154](https://github.com/moq-dev/demos/pull/154)), and replace the brittle raw-regex, post-build copy, and hardcoded-list shortcuts across `shared/`.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Scope `boy-package` in `.github/workflows/check.yml` to only run when `boy/rs`, `shared/rs`, `Cargo.toml`, `Cargo.lock`, or `flake.*` change (rejected: reverting `boy-package` entirely; keeping it running on every code push).
- ✅ Harden `shared/release.ts` preflight to fail closed and clean up `shared/invariants/` regex/list shortcuts in this quest (rejected: skipping release/invariant cleanup).

Implementation guidance:
- **Path-filter `boy-package` in CI (`.github/workflows/check.yml`, `flake.nix`):**
  - Add a `boy` output to the `changes` job in `.github/workflows/check.yml` that is `true` only when `git diff --name-only "$BEFORE" "$SHA"` touches any input read by `boy/rs/default.nix`: `boy/rs/`, `boy/wire.json`, `shared/rs/`, `Cargo.toml`, `Cargo.lock`, any workspace member `Cargo.toml` (`**/Cargo.toml`, including `shared/gpu-bridge/Cargo.toml`), `rust-toolchain.toml`, `flake.nix`, `flake.lock`, or `.github/workflows/check.yml` (fail-closed to `true` on initial/empty `$BEFORE`), and gate `boy-package` on `needs.changes.outputs.boy == 'true'`.
  - Remove the stale `MoQ World` reference from `flake.nix:2` (retired in [#145](https://github.com/moq-dev/demos/pull/145)).
- **Fail-closed release preflight & topological publish order (`shared/release.ts`, `shared/release.test.ts`):**
  - Fix the silent-skip hole at `shared/release.ts:60-66`: when `old === version && published !== integrity` on a package with `@moq/demo-*` dependencies, do not silently skip with `::warning::` on arbitrary source changes. Either fail closed unless the unpacked file diff against the previous release is strictly limited to rewritten `@moq/demo-*` dependency ranges in `package.json`, or require bumping dependents whenever their tarball changes.
  - Replace the hardcoded `@moq/demo-ui` wave-1 ordering (`shared/release.ts:194-205`) with topological ordering over sibling `@moq/demo-*` dependencies, and strip local Git env vars (`git rev-parse --local-env-vars`, matching `shared/invariants/published.ts:192-201`) in `baseline()`'s `git` helper (`shared/release.ts:90-91`).
  - Note for the next release (`bump` skill): `@moq/demo-ui` and `@moq/demo-voice` shipped feature/API additions on patch `0.1.1` in [#165](https://github.com/moq-dev/demos/pull/165)/[#168](https://github.com/moq-dev/demos/pull/168); bump minor on the next API change.
- **Remove unvalidated `yard_layout.json` copy & simplify invariant checks:**
  - Remove `&& cp src/yard_layout.json pkg/src/ && chmod 644 pkg/src/yard_layout.json` from `fleet/web/package.json:40` so `shared/package.ts` validates 100% of packed files (`fleet/web/smoke.ts:8` can import `../sim/yard_layout.json` directly, and once PR #174 imports `yard_layout.json` from TS, Rolldown bundles it cleanly).
  - Replace the raw-regex check in `shared/package.ts:201` (`checkWorker()`, which already uses `rolldown/utils` `modules()` / `Visitor`) with AST import checks so comments/strings cannot false-positive. Keep the regex in `shared/invariants/published.ts:183-189` (`imports()`, which also scans `.css` and `.html` files that a JS parser cannot parse) and keep the explicit five-entry `localCrates` allowlist (`published.ts:98-110`) so a vendored `moq-*` crate added to `[workspace].members` cannot exempt itself.
  - Shrink `shared/invariants/clock.test.ts:38-60` from 23 hardcoded demo file paths to a small representative set (active demo file, excluded test, excluded `carla/web`, excluded smoke/harness), and switch `.githooks/pre-push.test.sh:6-7` from `$PWD/.tmp` to `mktemp -d` under `$TMPDIR`.

Verification when executing:
- Run `just ci`, `just check-pack-consumer`, and `bun shared/release.ts --dry-run`.

## Related

- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - will consume `yard_layout.json` in `fleet/web/src/`
