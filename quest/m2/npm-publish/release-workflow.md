# [S] Add OIDC npm release workflow and publish initial demo packages

## Goal

Add the OIDC npm release workflow (`.github/workflows/release-js.yml` + `shared/release.ts`), publish initial versions of `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` to npm with wave-ordered registry verification, confirm live npm readback in a clean external consumer (including Cloudflare Worker `/voice/token` dry-run and browser bundle), and document npm installation alongside git-submodule consumption in `shared/ui/EMBED.md` and `README.md`.

Non-goals: dropping the `demos` submodule inside `moq-dev/moq.dev` (tracked in `moq-dev/moq.dev`), publishing `@moq/demo-carla` or other demos (`stage/`, `pointcloud/`, `hang/`, `world/`), or changing demo runtime UX.

## Plan

### 1. Release script (`shared/release.ts`) and workflow (`.github/workflows/release-js.yml`)

Model on `moq-dev/moq/.github/workflows/release-js.yml`, `moq-dev/moq/js/common/release.ts`, and `moq-dev/moq/js/common/propagation.ts`:

- **Workflow security and triggers (`.github/workflows/release-js.yml`):**
  - `permissions: { contents: read, id-token: write }`.
  - Trigger on `push` to the protected `release` branch (paths: `shared/ui/**`, `shared/package.ts`, `shared/pack-smoke.ts`, `shared/release.ts`, `boy/web/**`, `fleet/web/**`, `voice/**`, `package.json`, `bun.lock`, `.github/workflows/release-js.yml`) plus `workflow_call` (strictly read-only dry-run). PRs and non-`release` branches never deploy to the `npm` environment and never publish.
  - Concurrency: publishing runs serialize on `release-js-publish` (`cancel-in-progress: false`); dry-runs use a per-ref group (`cancel-in-progress: true`).
  - Job guard: `if: github.repository_owner == 'moq-dev'`, `environment: ${{ github.event_name == 'push' && 'npm' || '' }}`.
  - Use pinned action SHAs matching `.github/workflows/check.yml` (`actions/checkout`, `DeterminateSystems/nix-installer-action`) plus `actions/setup-node` (`registry-url: 'https://registry.npmjs.org'`, `package-manager-cache: false`), with zero cross-branch caches on publishing runs. Use `pkgs.nodejs_24` (already in `flake.nix:61`, shipping npm >= 11.5.1 for OIDC Trusted Publishing) and `bun install --frozen-lockfile`.
- **Wave-ordered publishing (`shared/release.ts` + `just release-js`):**
  - Discover publishable packages via `"build:pkg"` / `"release"` scripts (`@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`)—never relying on `!pkg.private` since source manifests stay `"private": true`.
  - Preflight against `RELEASE_BASE`: when `RELEASE_BASE` is all zeroes (`0000000000000000000000000000000000000000` on an initial `release` branch creation) or the `release` ref does not exist yet during a `workflow_call` dry-run, skip `git fetch` and treat the previous-version map as empty rather than failing. Otherwise refuse downgrades, recover unpublished versions from canceled runs, and compare `dist.integrity` when a version already exists on npm.
  - **Wave 1:** Build, pack, and publish `@moq/demo-ui` (`npm publish <tarball> --access public --provenance` from `shared/ui/pkg`), then poll `npm view @moq/demo-ui@<version> version --json --prefer-online` with `@moq/clock` backoff delays (up to ~7 minutes for npm's 300 s CDN metadata cache, failing immediately on non-E404 registry errors).
  - **Wave 2:** Once `@moq/demo-ui@^<version>` and all external `@moq/*` ranges resolve on npm, publish `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet`.
  - In dry-run mode (`DRY_RUN !== "false"` or `--dry-run`), run preflight, pack all four tarballs, verify sibling/external version ranges, run `shared/pack-smoke.ts` (plus `wrangler deploy --dry-run` via `nix develop .#web`), and publish nothing.
  - Add `"release": "bun <rel>/shared/release.ts"` to the four publishable `package.json` files and unit tests for `shared/release.ts` preflight/wave logic (using `@moq/clock`'s `Manual` clock).

### 2. Pre-merge dry-run, initial release cut, and live npm readback verification

- **Pre-merge (in the PR):** Run `just ci`, `shared/release.ts` unit tests (`Manual` clock), `DRY_RUN=true just release-js` (against `origin/release` or an empty baseline before the first cut), and `nix develop .#web --command wrangler deploy --dry-run` against the packed tarballs importing `@moq/demo-voice/worker`.
- **Release cut & live readback (immediately after merging to `main`):**
  - Fast-forward/push the protected `release` branch to `main` to trigger `.github/workflows/release-js.yml` in the `npm` environment via OIDC, and wait for the publish run to succeed.
  - Verify `bun info @moq/demo-ui @moq/demo-boy @moq/demo-voice @moq/demo-fleet` (and `npm view`) all resolve the newly published versions with provenance attestations.
  - In a clean temp directory outside this repo (no `file:` tarballs, no workspace symlinks), install `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` directly from npm, verify `@moq/net` resolves to a single version in the lockfile, run browser Vite + `bun build` smoke bundles, and run `nix develop .#web --command wrangler deploy --dry-run` against a minimal Cloudflare Worker importing `@moq/demo-voice/worker` (`/voice/token`).

### 3. Documentation and downstream handoff

- Update `shared/ui/EMBED.md` to document installing `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` from npm alongside git-submodule consumption, including single-instance `@moq/net` lockfile verification and `/assets/` + `/voice/token` setup.
- Update `README.md` to document published npm availability alongside submodule consumption.
- Once all four packages resolve on npm, post a follow-up update on `moq-dev/moq.dev` (`quest/m2/drop-demos-submodule.md` / [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455)) noting:
  - `@moq/demo-ui` replaces `@moq-demos/ui`.
  - `@moq/demo-fleet` replaces `@moq/demo-carla` (no `@moq/demo-carla` is published; sequence `#455` before or with dropping the `demos` submodule).
  - `voice/src/freeze.ts` on `demos@main` is now PR `#81`'s reworked implementation, and `@moq/demo-voice` dropped its `.` wrapper in favor of `./element` (`<moq-voice full>`).

## Required

- [Build, verify, and CI-gate npm tarballs](/quest/m2/npm-publish/package-builds.md) - renames `@moq/demo-ui`, splits internal test helpers, builds `pkg/` artifacts, and adds the offline tarball smoke gate

## Waiting

- Maintainer (action): Configure the GitHub `npm` Environment and protected `release` branch in `moq-dev/demos`, and register npmjs.com Trusted Publisher (OIDC) entries under the `@moq` org for `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` pointing to repository `moq-dev/demos`, workflow `.github/workflows/release-js.yml` (`release-js.yml`), and environment `npm` (performing a one-time initial placeholder publish under `@moq` first if npmjs requires a package to exist before Trusted Publisher settings appear, then revoking any bootstrap token). Check: `gh api repos/moq-dev/demos/environments/npm` returns the `npm` environment restricted to the `release` branch, `gh api repos/moq-dev/demos/branches/release/protection` (or `gh api repos/moq-dev/demos/rulesets`) confirms `release` is protected, and npmjs Trusted Publisher settings for all four packages list `moq-dev/demos` / `release-js.yml` / `npm`.

## Closes

- [#89](https://github.com/moq-dev/demos/issues/89)

## Related

- [Retire CARLA](/quest/m2/retire-carla.md) - unblocks after `moq-dev/moq.dev#455` switches `<moq-carla>` to `<moq-fleet>`
