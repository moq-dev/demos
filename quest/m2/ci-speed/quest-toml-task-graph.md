# [M] Define path- and workspace-scoped quest.toml task graph

## Goal

Declare every verification task in root `quest.toml` with path scoping, `workspace = "cargo"` / `workspace = "js"` unit selection, `task_cache = "public"`, `phase = "fast"` vs `main`, and `pr` / `gate` / `nightly` / `release-gate` tiers, then wire `just ci` and `.github/workflows/check.yml` to run `quest test --tier gate` so unrelated changes pay 0s for frozen `carla/`, offline `stage/`, untouched `rattle/` crates, untouched Rust crates, and unaffected demos.

## Plan

- **Root `quest.toml` `[repo]` settings:**
  - Keep `decisions = "orchestrator"`.
  - Add `task_cache = "public"`, `invalidate_all` (root `justfile`, `shared/jobs.sh`, etc.), `shell = ["package.json", "bun.lock"]`, and `[land] prune_empty_epics = true`.
  - Verify `quest check` and `quest test --explain-key <task>` across every task so cache digests are hermetic and contain no unintended repo-wide invalidations.
- **`phase = "fast"` (`tier = "pr"`) checks:**
  - `quest` (`quest check`), `biome`, `invariants` (`just check-invariants`), `shellcheck` + shell tests (`shared/jobs.test.sh`, `shared/upload-version.test.sh`, `shared/python/*.test.sh`, `shared/gpu-bridge/gpu.test.sh`, `.githooks/pre-push.test.sh` while the hook exists), `rust-fmt` (`cargo fmt --check`, paths `**/*.rs`, `Cargo.*`), and `rattle-fmt` (`snek fmt --check rattle`, paths `rattle/`, `snek.toml`).
- **Rust (`tier = "gate"`):**
  - `rs-check`: `workspace = "cargo"`, `cargo clippy --locked --features openh264 --all-targets $QUEST_CARGO_PACKAGES -- -D warnings` (or workspace-filtered script honoring `QUEST_CARGO_PACKAGES` and `--features openh264` only for packages that define it) + `cargo nextest run --locked $QUEST_CARGO_PACKAGES` (using `cargo-nextest`, already installed in the Nix devShell, to parallelize `fleet/worker`, `stage/godot`, `moq-boy`, and `browser_admission` instead of serial `cargo test`).
  - `gpu-bridge`: path-scoped to `shared/gpu-bridge/**` (until [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md) merges it into the root Cargo workspace).
  - `[setup.moq-boy-bin]`: builds `moq-boy` once with `cargo build --workspace --features openh264 --bin moq-boy` (sharing the unified workspace feature set with `rs-check`) and feeds `boy-smoke` and `gallery-smoke` via `after = ["moq-boy-bin"]` so `moq-boy` is never compiled twice or built when neither smoke is selected.
- **Rattle (`tier = "gate"`):**
  - Per-crate proof tasks (`rattle-boy-core`, `rattle-demos-follower`, `rattle-demos-lease`, structured cleanly so `m5` crates plug in with their transitive Rattle `paths` or `snek prove --check --affected`) running `snek toolchain && snek prove --check <crate> && snek upload --check <crate>` + `snek rs emit` diff, path-scoped strictly to `rattle/<crate>/` + `snek.toml` (0s on non-Rattle diffs, ~25–55s when a single Rattle crate changes).
  - Declare the full uncached `rattle-prove-all` (`snek prove --check --no-cache`) task at `tier = "nightly"` (executed by [`/quest/m2/ci-speed/async-nightly-and-release-gate.md`](/quest/m2/ci-speed/async-nightly-and-release-gate.md)).
- **JS/TS, packaging, Python, and CARLA (`tier = "gate"`):**
  - `js-check` / `js-test` / `js-build`: `workspace = "js"` honoring `$QUEST_UNITS` / `$QUEST_BUN_FILTERS`, with explicit `unit_inputs` and `unit_scope = "package"` where safe (else clean path-scoped package tasks) so editing `voice/` does not typecheck, test, and build all 9 packages.
  - `pack-consumer`: `just check-pack-consumer` (19s) path-scoped strictly to embed packaging files (`shared/ui/`, `boy/web/`, `fleet/web/`, `stage/web/`, `voice/`, `shared/{package,release,pack-smoke}.ts`, `shared/test/consumer/`, `tsconfig.json`, `package.json`, `bun.lock`).
  - `stage-python` (`just check-stage`) and `stage-differential` (`just stage-differential`, reusing the workspace build): path-scoped strictly to `stage/**` (and `shared/rs/**` for differential) so offline Stage R&D costs 0s on unrelated PRs.
  - `fleet-sim` (`just fleet-sim-check` + `just fleet-bridge-check`): path-scoped strictly to `fleet/**`.
  - `carla` (`just check-carla`, after shared scripts split out): path-scoped strictly to `carla/**` (saving 103s on every non-CARLA PR until [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md) deletes it).
- **Per-demo fast browser smokes (`tier = "gate"`):**
  - Declare separate `dev_shell = "smoke"` (or `smoke-ci` where Rust is needed) tasks for `boy-smoke`, `voice-smoke`, `sites-smoke`, `gallery-smoke`, `hang-smoke`, `fleet-layout-smoke`, and `stage-smoke`, each path-scoped to its demo directory plus `shared/ui/` and its imported `shared/test/` helpers (and `moq-boy-bin` for `boy-smoke` and `gallery-smoke`).
  - Keep `hang-test-media`, `fuzz-wire`, `gpu-bridge-miri`, and Nix package builds (`.#moq-boy`, `.#fleet-headless`, `.#stage-headless`) at `tier = "nightly"` / `tier = "release-gate"` in `quest.toml` (wired into workflows by [`/quest/m2/ci-speed/async-nightly-and-release-gate.md`](/quest/m2/ci-speed/async-nightly-and-release-gate.md)).
- **Wire `just ci` and `check.yml`:**
  - Have `just ci` (and `check.yml`'s `check` job) dispatch via `quest test --tier gate` (preserving `just check` / `just smoke` as explicit full-repo interactive recipes, or passing `--all` when requested).
  - Verify on a synthetic 1-file diff in `voice/` that `quest test --tier gate --json` selects only `voice` + fast invariants (0 Rust, 0 CARLA, 0 Stage, 0 Rattle, 0 unrelated smokes), and on a `rattle/boy_core/` diff selects only `rattle-boy-core` + `moq-boy` + `boy-smoke` / `gallery-smoke`.
- **Verification:** Run `quest check`, `quest test --tier gate --all` (or affected diffs across `voice/`, `rattle/boy_core/`, `fleet/web/`, `carla/`), and `quest test --explain-key` on every task.

## Related

- [Apply immediate CI, docs-only hook, and release-js compute cuts](/quest/m2/ci-speed/ci-hotfixes-and-release-scoping.md) - isolates `carla-sim-check` and unifies `--workspace` `moq-boy` builds first
- [Move expensive proofs, Nix builds, fuzzing, Miri, and multi-peer media tests to async nightly and release-gate](/quest/m2/ci-speed/async-nightly-and-release-gate.md) - consumes the `nightly` and `release-gate` tiers declared here
- [Switch moq-dev/demos onto Kixel Quest's self-hosted merge queue](/quest/m2/ci-speed/kixel-quest-merge-queue.md) - runs `quest test --tier gate --fail-fast` in `queue-build.yml`
