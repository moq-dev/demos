# [XS] Restore CI alert workflow permissions for ci-alert.yml v0.39.35

## Goal

Restore GitHub Actions CI failure alerting on `main` by adding `checks: read` to `.github/workflows/alert.yml`'s `alert` job `permissions:` block so `kixel-ai/quest/.github/workflows/ci-alert.yml@v0.39.35` starts and runs cleanly instead of failing immediately with `startup_failure`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Plan restoring `checks: read` in `.github/workflows/alert.yml` as a dedicated `[XS]` quest (rejected: patching workflow permissions inline outside a reviewed PR).

Context & culprit:
- [PR #67](https://github.com/moq-dev/demos/pull/67) (Dependabot takeover of `#60`) bumped `kixel-ai/quest/.github/workflows/ci-alert.yml` from `v0.39.32` to `v0.39.35`.
- `ci-alert.yml` `v0.39.35` added `checks: read` to its required `permissions:`, while `.github/workflows/alert.yml` only grants `actions: read` and `contents: read`.
- Every `Alert` run since `2026-12-29T16:48Z` (51 consecutive runs) failed with `startup_failure` (0 jobs), silently swallowing two actual `Check` failures on `main`.

Implementation guidance:
- Add `checks: read` under `jobs.alert.permissions` in `.github/workflows/alert.yml` (matching `kixel-ai/quest/.github/workflows/ci-alert.yml@e23109528a6149c357fb540a6ae709befda4f883`).
- Note: touches workflow `permissions:` (`trust_boundary`), so keep the diff strictly minimal and verify with `just ci` / YAML lint + confirm `Alert` no longer terminates in `startup_failure` after landing.
