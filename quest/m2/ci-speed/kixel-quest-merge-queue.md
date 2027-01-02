# [S] Switch moq-dev/demos onto Kixel Quest's self-hosted merge queue

## Goal

Move `moq-dev/demos` off local `.githooks/pre-push` + slow post-merge `ubuntu-latest` `check.yml` onto Kixel Quest's self-hosted merge queue (`quest-queue/main/candidate` and `quest-queue/release/candidate`) with persistent `/nix/store`, `mbx` Cargo caching, `quest test --tier gate --fail-fast`, and `quest ci post` telemetry into ClickHouse—eliminating ~5+ runner-minutes of cold Nix startup per merge and cutting typical `main` merges to 1–3 minutes.

## Plan

- **Add `.github/workflows/queue.yml` and `.github/workflows/queue-build.yml`:**
  - Follow Kixel Quest's standard `queue-run` pattern (`kixel-ai/quest/.github/actions/queue-run`, calling `moq-dev/demos/.github/workflows/queue-build.yml@main` so PR edits take effect only after landing and runner-group allowlists admit `main`'s copy alone).
  - Run `quest test --tier gate --fail-fast` for `refs/heads/quest-queue/main/candidate` (`timeout-minutes: 20`, catching hangs while enforcing the 10-minute merge ceiling) and `quest test --tier release-gate --fail-fast` for `refs/heads/quest-queue/release/candidate` with a separate higher timeout (e.g., `timeout-minutes: 60`, calibrated from measured `nightly.yml` runs so healthy `.#moq-boy` + uncached proofs + fuzz + Miri releases never time out), with `mbx: true`, `check-picks: true`, and `fetch-depth: 0`.
  - Add the separate ephemeral `ubuntu-latest` `post` job (`id-token: write`, checking out `refs/heads/main`) calling `quest ci post` so merge-queue timings and stage metrics flow into ClickHouse `v_workflow_jobs` / `v_pr_benchmark`.
- **Handle `aarch64-linux` vs `x86_64-linux` platform constraints cleanly:**
  - Fix the hardcoded `.#checks.x86_64-linux.quest` in any surviving workflow/check to use the runner's own system (or `quest check` directly).
  - Before placing browser smokes or Rust/Rattle tasks on `[self-hosted, public-linux-arm64]`, verify `pkgs.playwright-driver.browsers`, SwiftShader, `openh264`, and `snek` on `aarch64-linux` (`azure-arm`). Route `stage-headless` (whose `stage/build/default.nix` pins `manylinux_2_28_x86_64.whl`) and any x86-only tasks to `[self-hosted, public]` / `[self-hosted, public-async]`.
- **Switch `nightly.yml` to `[self-hosted, public-async]` and retire duplicate `check.yml` / `.githooks/pre-push`:**
  - Route `.github/workflows/nightly.yml` jobs onto `[self-hosted, public-async]` (guarded by `github.ref == 'refs/heads/main'` per `HOSTS.md` policy).
  - Retire `.github/workflows/check.yml`'s duplicate post-merge `check` and `smoke` jobs once the merge queue gates every commit landing on `main`. Keep `alert.yml` watching `Nightly`, `Deploy Gallery`, `Deploy Hang`, `Deploy Sites`, and `Release JS` on `main`/`release` (do not add `Queue` unless `quest-queue/*/candidate` is added to `alert.yml`'s branch filter; `quest-land` already reports queue drops directly on PRs).
  - Delete `.githooks/pre-push`, `.githooks/pre-push.test.sh`, and `.githooks/docs-only` (fulfilling `.githooks/pre-push` line 2: `# Delete this hook once this repository's kixel.quest merge queue is live.`), drop the `pre-push` job and `.githooks/{pre-push,docs-only,pre-push.test.sh}` paths from `just check`'s `shellcheck` command, and delete the hook description in `README.md:40`.
- **Update `AGENTS.md` (note: trips `agent_rules` for human approval when this PR lands):**
  - Update the **Verification gates** section in `AGENTS.md` to document the 10-minute `main` merge ceiling, `quest test` (`pr` / `gate` / `nightly` / `release-gate`), and what runs automatically in `nightly` / `release-gate` vs locally.
- **Verification:** Dry-run `quest test --tier gate --fail-fast` and `quest test --tier release-gate --json`, verify `queue.yml` / `queue-build.yml` match `kixel-ai/quest/docs/github-actions.md`, confirm `quest check` passes, and observe the first live merge-queue landing completes in ≤10 minutes (target 1–3m warm) with telemetry ingested into ClickHouse.

## Waiting

- kixel-ai/dotfiles: onboard `moq-dev/demos` (repo ID `1514359468`) into `ci-runner-groups.toml` (`demos/.github/workflows/queue-build.yml@refs/heads/main` in `public` and optionally `public-linux-arm64`; `demos/.github/workflows/nightly.yml@refs/heads/main` in `public-async`), `quest-land.toml` (`main` + `release`), and `py/dotfiles/repo_settings/` rulesets (plus confirm Kixel Quest GitHub App webhook ingestion for `moq-dev/demos`). Check: `gh api repos/moq-dev/demos/rulesets` returns the `main`/`release` rulesets and `kixel-ai/dotfiles` `quest-land.toml` + `ci-runner-groups.toml` list `moq-dev/demos`.

## Required

- [Define path- and workspace-scoped quest.toml task graph](/quest/m2/ci-speed/quest-toml-task-graph.md) - `queue-build.yml` runs `quest test --tier gate --fail-fast`
- [Trim slow and flaky smokes and speed up heavy JS DOM tests](/quest/m2/ci-speed/trim-slow-and-flaky-smokes-and-dom-tests.md) - prevents flaky `sites`/`hang` smokes from evicting innocent PRs from the merge queue
- [Move expensive proofs, Nix builds, fuzzing, Miri, and multi-peer media tests to async nightly and release-gate](/quest/m2/ci-speed/async-nightly-and-release-gate.md) - ensures `nightly.yml` and `release-gate` exist before retiring `check.yml` and routing `nightly.yml` to `public-async`
