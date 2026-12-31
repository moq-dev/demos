# [S] Prepare the protected npm release workflow

## Goal

Add and verify the OIDC npm release workflow (`.github/workflows/release-js.yml` + `shared/release.ts`), with a dry-run gate that packs and consumes the five embed packages, and document npm installation alongside git-submodule consumption in `shared/ui/EMBED.md` and `README.md`.

Non-goals: dropping the `demos` submodule inside `moq-dev/moq.dev`, publishing retiring `@moq/demo-carla` or non-target demos (`world/`, `pointcloud/`, `hang/`), or changing demo runtime UX.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Publish `@moq/demo-ui` and the four active embeds (`@moq/demo-{boy,voice,fleet,stage}`) in a dedicated follow-up quest after packaging and standalone tarball verification land (skipping retiring `@moq/demo-carla`).
- ✅ Configured and verified the GitHub `npm` environment restricted to `release` and the protected `release` branch on 2026-12-30, using the `Release branch` ruleset (`id: 30930187`).

Decided 2026-12-31 (maintainer, `/quest-run`):
- ✅ An agent may publish the `0.0.0` placeholders and register the five Trusted Publishers once signed in to npm (done the same day). This does not authorize releasing real versions.

### 1. OIDC release workflow (`.github/workflows/release-js.yml`), `shared/release.ts`, and alerting

Model on `moq-dev/moq/.github/workflows/release-js.yml`, `moq-dev/moq/js/common/release.ts`, and `moq-dev/moq/js/common/propagation.ts`:

- ✅ Create `.github/workflows/release-js.yml` (`name: Release JS`) with `permissions: { contents: read, id-token: write }`.
- ✅ Trigger only on `push` to the protected `release` branch with the requested paths, keep `DRY_RUN=true just release-js` for local/PR dry-runs, gate the `npm` environment and publishing on the protected push, and serialize release runs.
- ✅ Use pinned checkout, Nix installer and setup-node actions, the pinned Nix `nodejs_24`, frozen Bun installs, and no cross-branch publishing cache.
- ✅ Update `.github/workflows/alert.yml` to include `Release JS` and the `release` branch.
- ✅ Keep source manifests private, discover the five packages through `build:pkg` and `release` scripts, preflight `RELEASE_BASE`, recover canceled versions, compare npm `dist.integrity`, validate dependencies in two waves, and publish only in the protected release context.
- ✅ Gate every run with `just ci` and exact-tarball `just check-pack-consumer`. Dry runs pack, validate, and publish nothing.
- ✅ Add `@moq/clock` Manual-clock unit coverage, Biome clock configuration, package release scripts, and `just release-js`.

### 2. Pre-merge dry-run

- ✅ Run `just ci`, shared release unit tests with `Manual`, `DRY_RUN=true just release-js`, and `just check-pack-consumer`, including the Wrangler Worker dry run.

The post-merge release cut, live npm readback and downstream handoff are tracked in [`npm-embed-release-cut.md`](/quest/m2/npm-embed-release-cut.md). They require the maintainer's explicit approval before pushing `release` because that action publishes real versions.

### 3. Documentation before release

- ✅ Update `shared/ui/EMBED.md` and `README.md` with npm installation for all five packages alongside git-submodule consumption, single-instance `@moq/net` lockfile verification, `/assets/`, and `/voice/token` setup.

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocks after `moq-dev/moq.dev#455` switches `<moq-carla>` to `<moq-fleet>`
