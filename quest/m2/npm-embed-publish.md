# [S] Publish @moq/demo-ui and active @moq/demo-* embeds to npm

## Goal

Publish `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage` to npm from a clean, pinned commit with repeatable release automation and verified tarballs so `moq-dev/moq.dev` can install versioned releases from npm and drop the `demos` git submodule completely.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Publish `@moq/demo-ui` and the four active embeds (`@moq/demo-{boy,voice,fleet,stage}`) in a dedicated follow-up quest after packaging and standalone tarball verification land (skipping retiring `@moq/demo-carla`).

Implementation guidance:
- Remove `"private": true` on the 5 packages (`shared/ui`, `boy/web`, `voice`, `fleet/web`, `stage/web`) and align their initial published version across all 5 packages (matching the current `@moq/*` dependency range cleanly).
- Add a clean release/publish workflow (or `just publish-npm` / tag-triggered GitHub Actions workflow using npm trusted publishing / provenance, mirroring `moq-dev/moq`'s JS release pattern) that runs `just ci`, `just check-pack`, and `just check-pack-consumer` before publishing `@moq/demo-ui` first, then `@moq/demo-{boy,voice,fleet,stage}`.
- Verify the live npm registry after publication:
  - `npm view @moq/demo-ui @moq/demo-boy @moq/demo-voice @moq/demo-fleet @moq/demo-stage version` all resolve cleanly.
  - Install all 5 packages straight from npm in a clean disposable Vite + Wrangler project and verify typecheck, bundle, worklet/WASM asset hosting, and `@moq/demo-voice/worker` bundling.
- Update `README.md` and `shared/ui/EMBED.md` with npm install instructions and comment on `moq-dev/moq.dev` (`moq-dev/moq.dev#455`, `moq-dev/moq.dev#460`, and `drop-demos-submodule`) once published.

## Required

- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md) - establishes built dist/d.ts/CSS exports and standalone tarball verification before publishing

## Closes

- [#89](https://github.com/moq-dev/demos/issues/89)
