# [S] Apply immediate CI, docs-only hook, and release-js compute cuts

## Goal

Eliminate the highest-ROI wasted compute in `.githooks/docs-only`, `.github/workflows/check.yml`, `justfile`, `.github/workflows/release-js.yml`, and `.github/workflows/deploy-*.yml` immediately—without waiting for `quest.toml` or self-hosted runners—so quest-only PRs editing `quest/**/README.md` stop triggering 15-minute CI runs, `Cargo.toml` edits stop causing 15–23m cold Rust rebuilds, `carla` checks stop leaking shared-script checks, and `release-js` stops compiling Rust/CARLA/Stage/Rattle just to publish 5 npm packages.

## Plan

- **Fix `.githooks/docs-only` (and `.githooks/pre-push.test.sh`):**
  - Replace the overly broad `/\/README\.md$/` rejection with an explicit list of published npm package READMEs (`^(shared/ui|boy/web|fleet/web|stage/web|voice)/README\.md$`) plus `(^|\/)(AGENTS|CLAUDE)\.md$` and `^fleet/sim/ASSETS\.md$`.
  - Allow `quest/**/README.md` (and root `README.md` / `VISION.md`) through as docs-only so quest-only PRs run only `quest check` instead of 15+ minutes of `check` + `smoke` + `smoke-hang-media`.
  - Add regression cases to `.githooks/pre-push.test.sh` covering `quest/m2/README.md` (docs-only) and `boy/web/README.md` (code-affecting).
- **Stop cold Rust rebuilds, redundant `moq-boy` builds, and uncached Rattle proofs in `.github/workflows/check.yml` and `justfile`:**
  - Add `restore-keys:` (`cargo-${{ runner.os }}-${{ runner.arch }}-`) to the Cargo `actions/cache` step in `check.yml` (and `actions/cache/restore` in `smoke`) so `Cargo.toml`/`Cargo.lock` edits reuse compiled dependencies instead of paying 15.4m in `check` + 7.7m in `smoke`.
  - Delete the redundant `cargo build --features openh264 --bin moq-boy` line in `check.yml`'s `check` job (it omitted `--workspace`, broke feature unification from `cargo test --workspace --features openh264`, added 3m55s on cache misses, and couldn't warm the parallel `smoke` job anyway).
  - Unify `just _smoke-build` on `cargo build --workspace --features openh264 {{ prepend("--bin ", bins) }}` so local and CI smoke builds share one Cargo feature set and build cache with `check-rs`.
  - Expand `check.yml`'s snek cache paths to persist the full `~/.cache/snek` proof/step cache (not just `rattle` + `runners`, which left every CI run at `0 reused`), with a `restore-keys:` prefix (`snek-${{ runner.os }}-${{ runner.arch }}-`), and gate `snek upload --check` in `check.yml` on `rattle/**` or `snek.toml` changing (via a `rattle` output in `changes`).
- **Isolate `carla` checks from shared scripts ahead of path-scoping:**
  - Move `shellcheck -x shared/python/*.sh shared/python/systemd/*.sh`, `shared/python/python.test.sh`, `shared/python/systemd/install-user-service.test.sh`, and `shared/gpu-bridge/gpu.test.sh` out of `carla-sim-check` into a dedicated `check-shared` (or `gpu-bridge-check` for `gpu.test.sh`) recipe called by `just check`, so `check-carla` strictly covers `carla/**` (also simplifying [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md)).
- **Decouple `just release-js` / `.github/workflows/release-js.yml` from Rust/CARLA/Stage/Rattle:**
  - Extend `devShells.web` in `flake.nix` with `pkgs.nodejs_24` (or use a dedicated lean JS release shell without Rust, Clang, CMake, Python, or `snek`) so `release-js.yml` avoids the 177s full `nix develop` startup.
  - Change `just release-js` so it runs only JS/embed verification (`just check-invariants`, `just check-js`, `just build`, `bun shared/release.ts`—which runs `check-pack-consumer --tarballs`) instead of `just ci release` (which ran Rust, CARLA, Stage, and Rattle).
- **Tighten `deploy-{gallery,hang,sites}.yml` `paths:` triggers:**
  - Replace `"shared/test/**"` in all three deploy workflows with the exact smoke harness files their preview smokes import (`"shared/test/chromium.ts"`, `"shared/test/propagation.ts"`, `"shared/test/smoke.ts"`) so edits to unit-test helpers or `shared/test/consumer/**` do not trigger live Cloudflare Worker deploys.
- **Verification:** Run `just ci`, `.githooks/pre-push.test.sh`, and verify `just release-js` (dry run) runs cleanly in the lean JS shell without invoking `cargo`, `snek`, `carla`, or `pytest`.

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - moving shared script checks out of `carla-sim-check` here simplifies CARLA deletion there
- [Define path- and workspace-scoped quest.toml task graph](/quest/m2/ci-speed/quest-toml-task-graph.md) - builds on the clean `carla`/`shared` split and unified `--workspace` `moq-boy` build
