# [S] Parallelize just ci checks and builds and avoid redundant pre-push reruns

## Goal

Eliminate serial stalls in `justfile` (`check`, `check-js`, `build`, and `carla/build/plugin.test.sh`), enforce `biome check` in `just check-js`, fix `boy/web`'s misplaced `src/dist/` build output, and stop `.githooks/pre-push` from redundantly re-running full `just ci` on docs/quest-only pushes or already-verified clean commits—cutting wall-clock time and agent CPU/RAM usage per push while keeping shared-host concurrency bounded.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Parallelize independent `just` check/build phases behind a bounded job cap (`JOBS`), enforce `biome check` in `check-js`, and add docs-only + clean-tree HEAD-SHA stamp fast paths in `.githooks/pre-push` (rejected: unbounded parallelism that oversubscribes shared multi-agent hosts; weakening pre-push verification for code/config changes).

Implementation guidance:
- **Parallelize `justfile` with bounded concurrency (`justfile:12-65`, `package.json:15-19`, `sites/package.json:11-13`):**
  - Replace the 16 serial `bun run --cwd <pkg>` calls in `just check-js` (`justfile:45-61`) and 7 serial `bun run --cwd <pkg> build` calls in `just build` (`justfile:27-34`) with bounded parallel execution (e.g., `bun run --filter='*' --parallel` or a small bash job pool honoring a configurable `JOBS` / concurrency cap so N concurrent agents on one host do not thrash CPUs), and parallelize `sites/package.json:12-13`'s `vite build pub` and `vite build watch` before running `bun lib/headers.ts`.
  - Run top-level independent `just check` groups (`check-rs`, `check-js`, `check-carla`) concurrently with clean failure reporting (buffering or prefixing output so failing logs stay legible and non-zero exit codes propagate reliably).
  - Parallelize the 11 serial `without_*.so` shared-library compiles in `carla/build/plugin.test.sh:31-37` in the same bounded batch as its `.cpp` objects.
- **Fix `biome check` gap and `boy/web` `dist/` hygiene:**
  - Wire `bunx biome check .` into `just check-js` (matching the comment at `justfile:44` and root `package.json:21`'s `@biomejs/biome` devDependency), fixing any existing formatting/lint violations cleanly.
  - Set `build.outDir: "../dist"` (with `emptyOutDir: true`) in `boy/web/vite.config.ts:5-14` so Vite stops emitting `boy/web/src/dist/` inside `boy/web/tsconfig.json:10`'s `"include": ["src"]`, and update `boy/web/wrangler.jsonc` if it references the dist path.
- **Eliminate redundant `.githooks/pre-push` reruns (`.githooks/pre-push:1-19`, `justfile:18`):**
  - Skip wrapping `just ci` in `nix develop --command` when already inside the Nix devShell (`[ -n "${IN_NIX_SHELL:-}" ]` with `just`, `cargo`, and `bun` on `PATH`).
  - Add a docs/quest-only fast path: when every commit being pushed changes only `quest/**`, `docs/**`, or `*.md` files (checked via `git diff --name-only` against the pushed range's base/remote refs, falling back to full `just ci` if the diff cannot be determined), run lightweight `quest check` (when `quest` is on `PATH`) instead of full Rust+TS+Python+Vite `just ci`.
  - Write a clean-tree HEAD-SHA stamp safely: **before** starting the first check in `just ci`, record `start_head=$(git rev-parse HEAD)` and verify `git status --porcelain` is empty; **after** every check passes, verify `git rev-parse HEAD == "$start_head"` and `git status --porcelain` is still empty before writing `start_head` to `$(git rev-parse --git-dir)/ci-passed-head` (if the tree was dirty or `HEAD` moved mid-run, do not write the stamp). Have `.githooks/pre-push` skip re-running `just ci` only when the working tree and index are clean and every pushed commit tip equals the stamped SHA (automatically invalidated by any edit, amend, or rebase).
- **Validation:**
  - Verify `just ci` passes cleanly with parallel jobs and `biome check`, confirm `boy/web/dist` (not `boy/web/src/dist`) is emitted, and test `.githooks/pre-push` behavior across code-change, clean-stamped-HEAD, and docs-only pushes.

## Related

- [Remove Playwright Chromium from default nix develop and slim and cache GitHub Actions](/quest/m2/slim-nix-shell-and-ci-workflows.md) - pairs with faster local `just ci` to speed up post-merge CI
- [Drop workspace wrangler bloat and scope bun test isolation to DOM and mock tests](/quest/m2/slim-node-modules-and-test-isolation.md) - further accelerates `check-js` test execution
