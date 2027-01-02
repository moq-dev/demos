# [S] Apply immediate CI, docs-only hook, and release-js compute cuts

## Goal

Eliminate the highest-ROI wasted compute in `.githooks/docs-only`, `.github/workflows/check.yml`, `justfile`, `.github/workflows/release-js.yml`, and `.github/workflows/deploy-*.yml` immediately—without waiting for `quest.toml` or self-hosted runners—so quest-only PRs editing `quest/**/README.md` stop triggering 15-minute CI runs, `Cargo.toml` edits stop causing 15–23m cold Rust rebuilds, `carla` checks stop leaking shared-script checks, and `release-js` stops compiling Rust/CARLA/Stage/Rattle just to publish 5 npm packages.

## Plan

- **Fix `.githooks/docs-only` (and `.githooks/pre-push.test.sh`):**
  - Keep the fail-closed nested-README rule (so any future embed package's `README.md` still triggers CI, preserving `.githooks/pre-push.test.sh:96`'s `new/embed/README.md` check) and exempt only `^quest/.*/README\.md$` (plus root `README.md` / `VISION.md`, which already pass) so quest-only PRs run only `quest check` instead of 15+ minutes of `check` + `smoke` + `smoke-hang-media`.
  - Add a regression case to `.githooks/pre-push.test.sh` covering `quest/m2/README.md` (docs-only) while keeping nested non-quest `README.md`s code-affecting, and update the hook description in `README.md:40`.
- **Stop cold Rust rebuilds, redundant `moq-boy` builds, and uncached Rattle proofs in `.github/workflows/check.yml` and `justfile`:**
  - Add `restore-keys:` (`cargo-${{ runner.os }}-${{ runner.arch }}-`) to the Cargo `actions/cache` step in `check.yml` (and `actions/cache/restore` in `smoke`) so `Cargo.toml`/`Cargo.lock` edits reuse compiled dependencies instead of paying 15.4m in `check` + 7.7m in `smoke`.
  - Eliminate the Cargo dev-dependency feature split between `check` and `smoke`: `cargo test --workspace --features openh264` and `clippy --all-targets` enable `tokio/test-util` (via `boy/rs/Cargo.toml` and `shared/rs/Cargo.toml` dev-dependencies), whereas `cargo build --features openh264 --bin moq-boy` omits dev-dependencies and forces a 3m55s–7m41s recompile of `tokio` and dependents. Unify `just _smoke-build` on the same dev-dependency feature set (e.g., `cargo build --workspace --features openh264 --all-targets` or building the `moq-boy` binary with the test feature unification) and delete the separate `cargo build --features openh264 --bin moq-boy` line in `check.yml` once both `check` and `smoke` share that exact cached build graph.
  - Expand `check.yml`'s snek cache paths to persist the full `~/.cache/snek` proof/step cache (not just `rattle` + `runners`, which left every CI run at `0 reused`), hash `hashFiles('snek.toml', 'rattle/**')` in the cache key (so edits under `rattle/` save updated proofs instead of freezing on an exact `snek.toml` hit) with `restore-keys: snek-${{ runner.os }}-${{ runner.arch }}-`, and gate `snek upload --check` in `check.yml` on `rattle/**` or `snek.toml` changing (via a `rattle` output in `changes`).
- **Isolate `carla` checks from shared scripts ahead of path-scoping:**
  - Move `shellcheck -x shared/python/*.sh shared/python/systemd/*.sh`, `shared/python/python.test.sh`, `shared/python/systemd/install-user-service.test.sh`, and `shared/gpu-bridge/gpu.test.sh` out of `carla-sim-check` into a dedicated `check-shared` (or `gpu-bridge-check` for `gpu.test.sh`) recipe called by `just check`, so `check-carla` strictly covers `carla/**` (also simplifying [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md)).
- **Decouple `just release-js` / `.github/workflows/release-js.yml` from Rust/CARLA/Stage/Rattle:**
  - Extend `devShells.web` in `flake.nix` with `pkgs.nodejs_24` (or use a dedicated lean JS release shell without Rust, Clang, CMake, Python, or `snek`) so `release-js.yml` avoids the 177s full `nix develop` startup.
  - Change `just release-js` so it runs only JS/embed verification (`just check-invariants`, `just check-js`, `just build`, `bun shared/release.ts`—which runs `check-pack-consumer --tarballs`) instead of `just ci release` (which ran Rust, CARLA, Stage, and Rattle).
- **Tighten `deploy-{gallery,hang,sites}.yml` `paths:` triggers:**
  - Replace `"shared/test/**"` in all three deploy workflows with the exact smoke harness files their preview smokes import (`"shared/test/chromium.ts"`, `"shared/test/propagation.ts"`, `"shared/test/smoke.ts"`, and `"shared/test/servers.ts"` imported by `smoke.ts`) so edits to unit-test helpers or `shared/test/consumer/**` do not trigger live Cloudflare Worker deploys.
- **Verification:** Run `just ci`, `.githooks/pre-push.test.sh`, and verify `just release-js` (dry run) runs cleanly in the lean JS shell without invoking `cargo`, `snek`, `carla`, or `pytest`.

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - moving shared script checks out of `carla-sim-check` here simplifies CARLA deletion there
- [Define path- and workspace-scoped quest.toml task graph](/quest/m2/ci-speed/quest-toml-task-graph.md) - builds on the clean `carla`/`shared` split and unified `--workspace` `moq-boy` build
