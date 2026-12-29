# [S] Remove Playwright Chromium from default nix develop and slim and cache GitHub Actions

## Goal

Remove the ~380 MiB Playwright Chromium closure from the default `nix develop` devShell (keeping it solely in `devShells.smoke`), add a lightweight `devShells.web` for web-only builds and deploys, eliminate redundant full-toolchain Nix evaluations and cross-site redeploys in `.github/workflows/deploy.yml`, and cache Cargo + Bun artifacts in `.github/workflows/check.yml`.

## Plan

Decided 2026-12-28 (from read-only resource/concurrency audit):
- ✅ Keep `PLAYWRIGHT_BROWSERS_PATH` exclusively in `devShells.smoke`, introduce `devShells.web` for web builds/deploys (with pinned `pkgs.wrangler`), split `deploy.yml` into per-target workflows with independent `paths` filters and concurrency groups, keep `CLOUDFLARE_API_TOKEN` scoped strictly to the separate Deploy step, and add Cargo/Bun caching to `check.yml` (rejected: shipping Chromium in every non-browser agent devShell; path-gating inside one shared concurrency group where newer pending pushes can drop queued deploys; merging install/build with the secret-bearing Deploy step).

Implementation guidance:
- **Split Nix devShells cleanly (`flake.nix:48-70`):**
  - Remove `inherit PLAYWRIGHT_BROWSERS_PATH;` from the default `shell` (`flake.nix:55-63`), keeping `PLAYWRIGHT_BROWSERS_PATH` in `devShells.smoke` (`flake.nix:64-70`) where Playwright browser runs actually happen (`just ci` is explicitly offline and never launches Chromium).
  - Coordinate with [`browser-tests-fresh-checkout.md`](/quest/m2/browser-tests-fresh-checkout.md): `hang-smoke` and `hang-test-media` run under `nix develop .#smoke`, while `world-smoke` builds `moq-world` with the default shell's Rust/C++ toolchain first and then invokes `bun run --cwd world/web smoke` with `devShells.smoke`'s `PLAYWRIGHT_BROWSERS_PATH` (or `nix develop .#smoke --command bun run --cwd world/web smoke` after `cargo build`), since `devShells.smoke` deliberately omits `cargo`/`clang`/`cmake`.
  - Add a minimal `devShells.web` exposing `bun`, `just`, pinned `wrangler` (for [`slim-node-modules-and-test-isolation.md`](/quest/m2/slim-node-modules-and-test-isolation.md)), and only the runtime tools web builds/deploys actually need (verify whether `nodejs_24` is needed for Vite/Wrangler or can be omitted from `devShells.web`).
- **Split and slim deploy workflows (`.github/workflows/deploy.yml:30-88`):**
  - Split `.github/workflows/deploy.yml` into dedicated per-target workflows (`.github/workflows/deploy-hang.yml` and `.github/workflows/deploy-sites.yml`), each with its own `on.push.paths` filter (`hang/**` vs `sites/**`, plus shared `shared/ui/**`, `package.json`, `bun.lock`, and its own workflow file) and its own `concurrency` group (`deploy-hang-${{ github.ref_name }}` / `deploy-sites-${{ github.ref_name }}`, `cancel-in-progress: false`) so queued pushes to one target can never drop or skip a pending deploy of the other target. Keep `workflow_dispatch` on `deploy-sites.yml` for `staging` / `live` promotion and update `.github/workflows/alert.yml:4` `workflows:` to watch both workflow names.
  - Switch both workflows from the full default `nix develop` shell to `nix develop .#web` (avoiding Rust 1.98.1, clang, cmake, Python, and Playwright Chromium downloads on every web deploy).
  - Collapse only install + build into one `nix develop .#web --command bash -euo pipefail -c ...` step (with Bun cache restored and **no** secrets in `env`), keeping Deploy as its own separate `nix develop .#web --command ...` step so `CLOUDFLARE_API_TOKEN` is never exposed to `bun install` or Vite build plugins.
- **Cache dependencies and collapse Nix entry in `.github/workflows/check.yml` (`.github/workflows/check.yml:12-25`):**
  - Collapse the two `nix develop --command` steps (`bun install --frozen-lockfile` + `just ci`) into one `nix develop --command bash -euo pipefail -c ...` step.
  - Add caching for Cargo (`Swatinem/rust-cache` covering root + bridge workspaces, or `actions/cache` on `~/.cargo` and `target/` keyed by `Cargo.lock` hashes) and Bun (`~/.bun/install/cache` keyed by `bun.lock`) so post-merge `main` runs stop recompiling ~1,000 Rust crates + vendored C++ OpenH264 from scratch.
- **Validation:**
  - Verify `nix flake check` / `nix develop --command just ci`, `nix develop .#web --command just build`, and `nix develop .#smoke --command env | grep PLAYWRIGHT_BROWSERS_PATH`, and confirm workflow YAML syntax (and pinned action SHAs matching existing workflow conventions).

## Related

- [Make browser smoke and media tests pass from a fresh nix develop checkout](/quest/m2/browser-tests-fresh-checkout.md) - coordinates `devShells.smoke` and pinned `moq`/`moq-relay` binaries for browser smoke recipes
- [Drop workspace wrangler bloat and scope bun test isolation to DOM and mock tests](/quest/m2/slim-node-modules-and-test-isolation.md) - determines how `deploy.yml` invokes pinned Wrangler once removed from workspace `devDependencies`
- [Parallelize just ci checks and builds and avoid redundant pre-push reruns](/quest/m2/parallel-ci-and-smart-pre-push.md) - speeds up the `just ci` step executed by `check.yml`
