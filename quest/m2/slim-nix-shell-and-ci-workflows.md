# [S] Remove Playwright Chromium from default nix develop and slim and cache GitHub Actions

## Goal

Remove the ~380 MiB Playwright Chromium closure from the default `nix develop` devShell (keeping it solely in `devShells.smoke`), add a lightweight `devShells.web` for web-only builds and deploys, eliminate redundant full-toolchain Nix evaluations and cross-site redeploys in `.github/workflows/deploy.yml`, and cache Cargo + Bun artifacts in `.github/workflows/check.yml`.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Keep `PLAYWRIGHT_BROWSERS_PATH` exclusively in `devShells.smoke`, introduce `devShells.web` for web builds/deploys, path-gate `deploy-hang` vs `deploy-sites`, and add Cargo/Bun caching to `check.yml` (rejected: shipping Chromium in every non-browser agent devShell; running full Rust+C+++Python+Chromium Nix shells six times per deploy).

Implementation guidance:
- **Split Nix devShells cleanly (`flake.nix:48-70`):**
  - Remove `inherit PLAYWRIGHT_BROWSERS_PATH;` from the default `shell` (`flake.nix:55-63`), keeping `PLAYWRIGHT_BROWSERS_PATH` in `devShells.smoke` (`flake.nix:64-70`) where Playwright browser runs actually happen (`just ci` is explicitly offline and never launches Chromium).
  - Coordinate with [`browser-tests-fresh-checkout.md`](/quest/m2/browser-tests-fresh-checkout.md): ensure browser smoke/media recipes (`just hang-smoke`, `just hang-test-media`, `just world-smoke` or README instructions) either enter `nix develop .#smoke` when `PLAYWRIGHT_BROWSERS_PATH` is unset or document `nix develop .#smoke --command ...`, so fresh-checkout browser tests keep working without bloating every non-browser agent shell.
  - Add a minimal `devShells.web` exposing `bun`, `just`, and only the runtime tools web builds/deploys actually need (verify whether `nodejs_24` is needed for Vite/Wrangler or can be omitted from `devShells.web`).
- **Slim and path-gate `.github/workflows/deploy.yml` (`.github/workflows/deploy.yml:30-88`):**
  - Switch both `deploy-hang` and `deploy-sites` from the full default `nix develop` shell to `nix develop .#web` (avoiding Rust 1.98.1, clang, cmake, Python, and Playwright Chromium downloads on every web deploy), and collapse each job's 3 separate `nix develop --command` calls into a single shell invocation (with Bun cache restored).
  - Add a lightweight `changes` gate job (or push diff check, bypassed on `workflow_dispatch`) so a push touching only `hang/**` does not rebuild and redeploy `moq.pub`/`moq.watch` (and a push touching only `sites/**` does not rebuild and redeploy `hang.live`), while changes to `shared/ui/**`, `package.json`, `bun.lock`, or `.github/workflows/deploy.yml` still deploy both.
- **Cache dependencies and collapse Nix entry in `.github/workflows/check.yml` (`.github/workflows/check.yml:12-25`):**
  - Collapse the two `nix develop --command` steps (`bun install --frozen-lockfile` + `just ci`) into one `nix develop --command bash -euo pipefail -c ...` step.
  - Add caching for Cargo (`Swatinem/rust-cache` covering root + bridge workspaces, or `actions/cache` on `~/.cargo` and `target/` keyed by `Cargo.lock` hashes) and Bun (`~/.bun/install/cache` keyed by `bun.lock`) so post-merge `main` runs stop recompiling ~1,000 Rust crates + vendored C++ OpenH264 from scratch.
- **Validation:**
  - Verify `nix flake check` / `nix develop --command just ci`, `nix develop .#web --command just build`, and `nix develop .#smoke --command env | grep PLAYWRIGHT_BROWSERS_PATH`, and confirm workflow YAML syntax (and pinned action SHAs matching existing workflow conventions).

## Related

- [Make browser smoke and media tests pass from a fresh nix develop checkout](/quest/m2/browser-tests-fresh-checkout.md) - coordinates `devShells.smoke` and pinned `moq`/`moq-relay` binaries for browser smoke recipes
- [Drop workspace wrangler bloat and scope bun test isolation to DOM and mock tests](/quest/m2/slim-node-modules-and-test-isolation.md) - determines how `deploy.yml` invokes pinned Wrangler once removed from workspace `devDependencies`
- [Parallelize just ci checks and builds and avoid redundant pre-push reruns](/quest/m2/parallel-ci-and-smart-pre-push.md) - speeds up the `just ci` step executed by `check.yml`
