# [S] Publish @moq/demo-ui and active @moq/demo-* embeds to npm

## Goal

Add the OIDC npm release workflow (`.github/workflows/release-js.yml` + `shared/release.ts`), publish initial versions of `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage` to npm from a clean, pinned commit with wave-ordered registry verification, confirm live npm readback in a clean external consumer (including Cloudflare Worker `/voice/token` dry-run and browser bundle), and document npm installation alongside git-submodule consumption in `shared/ui/EMBED.md` and `README.md` so `moq-dev/moq.dev` can drop the `demos` git submodule completely.

Non-goals: dropping the `demos` submodule inside `moq-dev/moq.dev` (tracked in `moq-dev/moq.dev`), publishing retiring `@moq/demo-carla` or non-target demos (`world/`, `pointcloud/`, `hang/`), or changing demo runtime UX.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Publish `@moq/demo-ui` and the four active embeds (`@moq/demo-{boy,voice,fleet,stage}`) in a dedicated follow-up quest after packaging and standalone tarball verification land (skipping retiring `@moq/demo-carla`).

### 1. OIDC release workflow (`.github/workflows/release-js.yml`), `shared/release.ts`, and alerting

Model on `moq-dev/moq/.github/workflows/release-js.yml`, `moq-dev/moq/js/common/release.ts`, and `moq-dev/moq/js/common/propagation.ts`:

- **Workflow security, triggers, and CI alerting:**
  - Create `.github/workflows/release-js.yml` (`name: Release JS`) with `permissions: { contents: read, id-token: write }`.
  - Trigger only on `push` to the protected `release` branch (paths: `shared/ui/**`, `shared/package.ts`, `shared/pack-smoke.ts`, `shared/release.ts`, `boy/web/**`, `fleet/web/**`, `stage/web/**`, `voice/**`, `package.json`, `bun.lock`, `.github/workflows/release-js.yml`), keeping `DRY_RUN=true just release-js` for local/PR dry-runs. Gate both `environment` and publishing explicitly on `github.event_name == 'push' && github.ref == 'refs/heads/release'` (`environment: ${{ github.event_name == 'push' && github.ref == 'refs/heads/release' && 'npm' || '' }}`) with `if: github.repository_owner == 'moq-dev'` and serialized concurrency (`group: release-js-publish`, `cancel-in-progress: false`).
  - Use pinned action SHAs matching `.github/workflows/check.yml` (`actions/checkout`, `DeterminateSystems/nix-installer-action`) plus `actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v6` (`registry-url: 'https://registry.npmjs.org'`, `package-manager-cache: false`) with zero cross-branch caches on publishing runs. Use `pkgs.nodejs_24` (already in `flake.nix:61`, shipping npm >= 11.5.1 for OIDC Trusted Publishing) and `bun install --frozen-lockfile`.
  - Update `.github/workflows/alert.yml` to include `Release JS` in `workflows:` and `release` in `branches:` so failed partial/full release runs alert immediately.
- **Wave-ordered publishing (`shared/release.ts` + `just release-js`):**
  - Keep `"private": true` on the five source `package.json` files (staged `pkg/package.json` strips `private`); discover publishable packages via `"build:pkg"` / `"release"` scripts (`@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, `@moq/demo-stage`). Align initial package versions cleanly (above any `0.0.0` bootstrap placeholder); the maintainer bumps package versions in `package.json` on `main` (per semver) before fast-forwarding `release`.
  - Preflight against `RELEASE_BASE`: when `RELEASE_BASE` is all zeroes (`0000000000000000000000000000000000000000` on initial `release` branch creation) or the `release` ref does not exist yet during a dry-run, skip `git fetch` and treat the previous-version map as empty rather than failing. Otherwise refuse downgrades, recover unpublished versions from canceled runs, and compare `dist.integrity` when a version already exists on npm.
  - **Gate before wave 1 on every run (including real publishes):** Run `just ci` (which runs `just check-pack`) and `just check-pack-consumer` on the **exact packed tarballs** before publishing anything so a broken export on `main` can never publish irreversible bad versions.
  - **Wave 1:** Publish `@moq/demo-ui` (`npm publish <tarball> --access public --provenance` from `shared/ui/pkg`), then poll `npm view @moq/demo-ui@<version> version --json --prefer-online` using `@moq/clock` backoff delays (up to ~7 minutes to ride out npm's 300 s CDN metadata cache, throwing immediately on non-E404 registry errors).
  - **Wave 2:** Once `@moq/demo-ui@^<version>` and all external `@moq/*` ranges resolve on npm, publish `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage`.
  - In dry-run mode (`DRY_RUN !== "false"` or `--dry-run`), run preflight, pack all five tarballs, verify sibling/external version ranges, run `just check-pack-consumer`, and publish nothing.
  - Add `"release": "bun <rel>/shared/release.ts"` to the five publishable `package.json` files, add `shared/release.ts` to `biome.jsonc`'s `@moq/clock` lint override and `shared/invariants/clock.test.ts`'s `locked` list, and add unit tests for `shared/release.ts` preflight/wave logic using `@moq/clock`'s `Manual` clock.

### 2. Pre-merge dry-run, initial release cut, and live npm readback verification

- **Pre-merge (in the PR):** Run `just ci`, `shared/release.ts` unit tests (`Manual` clock), `DRY_RUN=true just release-js`, and `just check-pack-consumer` (including `nix develop .#web --command wrangler deploy --dry-run` on `@moq/demo-voice/worker`).
- **Release cut & live readback (immediately after merging to `main`):**
  - Fast-forward/push the protected `release` branch to `main` to trigger `.github/workflows/release-js.yml` in the `npm` environment via OIDC, and wait for the publish run to succeed.
  - Verify `npm view @moq/demo-ui @moq/demo-boy @moq/demo-voice @moq/demo-fleet @moq/demo-stage version` (and `bun info`) all resolve the published versions with provenance attestations.
  - Install all five packages directly from npm (no `file:` tarballs, no workspace symlinks) in a clean disposable Vite + Wrangler project outside this repo and verify single-instance `@moq/net` resolution in the lockfile, strict `tsc --noEmit`, Vite + `bun build` browser bundles, `/assets/` worklet/WASM hosting, and `nix develop .#web --command wrangler deploy --dry-run` bundling `@moq/demo-voice/worker` (`/voice/token`).

### 3. Documentation and downstream handoff

- Update `shared/ui/EMBED.md` and `README.md` to document installing `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage` from npm alongside git-submodule consumption, including single-instance `@moq/net` lockfile verification and `/assets/` + `/voice/token` setup.
- Once all five packages resolve on npm:
  - Post a follow-up update on `moq-dev/moq.dev` (`moq-dev/moq.dev#455`, `moq-dev/moq.dev#460`, and `drop-demos-submodule`) noting:
    - `@moq/demo-ui` replaces `@moq-demos/ui`.
    - `@moq/demo-fleet` replaces `@moq/demo-carla` (no `@moq/demo-carla` is published; sequence `#455` before or with dropping the `demos` submodule), and `@moq/demo-stage` is published for `#460`.
    - `voice/src/freeze.ts` on `demos@main` is now PR `#81`'s reworked implementation; when migrating `src/components/voice-demo.astro` from `@moq/demo-voice` (`.`) to plain-DOM `<moq-voice full>` via `@moq/demo-voice/element`, keep calling `publishAssets("/assets/")` and `watchAssets("/assets/")` before registering the element (so CSPs refusing `blob:` keep working audio worklets) and pass `url` (built from `PUBLIC_VOICE_RELAY_URL` + `PUBLIC_VOICE_PROJECT`) and `site-key` (`PUBLIC_TURNSTILE_SITE_KEY`) explicitly.
  - Notify submodule hosts (`kixel.ai` / `moq.pro`) that `@moq-demos/ui` was renamed to `@moq/demo-ui` so they update their workspace dependency key and imports on their next `demos` submodule bump.

## Required

- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md) - establishes built `pkg/` JS/`.d.ts`/CSS exports, `#100` fix, and offline/online tarball verification before publishing

## Waiting

- Maintainer (action): Configure the GitHub `npm` Environment (deployment branch restricted to `release`) and protected `release` branch in `moq-dev/demos`, and register npmjs.com Trusted Publisher (OIDC) entries under the `@moq` org for `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage` pointing to repository `moq-dev/demos`, workflow `release-js.yml`, and environment `npm`. If npmjs requires packages to exist before configuring Trusted Publishers, publish a one-time `0.0.0` placeholder for each (below the real `0.1.0`/`0.2.0` package versions) and immediately revoke the bootstrap token. Check: `gh api repos/moq-dev/demos/environments/npm` returns the `npm` environment restricted to `release`, `gh api repos/moq-dev/demos/branches/release/protection` (or `gh api repos/moq-dev/demos/rulesets`) confirms `release` is protected, and npmjs Trusted Publisher settings for all five packages list `moq-dev/demos` / `release-js.yml` / `npm`.

## Closes

- [#89](https://github.com/moq-dev/demos/issues/89)

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocks after `moq-dev/moq.dev#455` switches `<moq-carla>` to `<moq-fleet>`
