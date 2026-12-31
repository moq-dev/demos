# [S] Cut and verify the npm embed release

## Goal

After the protected release workflow is merged, publish the first real versions of `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage`, verify them from a clean external consumer, and hand off the npm migration to downstream hosts.

The implementation PR prepared the OIDC workflow, dry-run gate, exact-tarball consumer checks, Manual-clock tests, and pre-release documentation. The remaining work starts only after that PR is merged.

## Plan

- Check the five Trusted Publishers with `npm trust list`. If npm expired an unused publisher, the maintainer re-registers it for `release-js.yml` and the `npm` environment with `npm trust github ... --allow-publish`.
- Fast-forward and push `release` only after approval, then wait for the Release JS workflow to succeed.
- Verify `npm view` and `bun info` for all five packages, including provenance.
- Install the packages from npm in a clean disposable Vite and Wrangler project. Verify one `@moq/net` lockfile resolution, strict TypeScript, Vite and Bun browser bundles, `/assets/` hosting, and the `/voice/token` Worker dry run.
- Update `moq-dev/moq.dev#455`, `moq-dev/moq.dev#460`, and `drop-demos-submodule` with the package mapping and Voice integration details. `@moq/demo-ui` replaces `@moq-demos/ui`; `@moq/demo-fleet` replaces the unpublished `@moq/demo-carla`, so `#455` lands before or with dropping the submodule; and `@moq/demo-stage` covers `#460`. Voice mounts plain-DOM `<moq-voice full>` from `@moq/demo-voice/element` with `publishAssets("/assets/")`, `watchAssets("/assets/")`, an explicit `url`, and `site-key`, matching the removed legacy `"."` export. Notify `kixel.ai` and `moq.pro` that `@moq-demos/ui` is now `@moq/demo-ui`.

## Waiting

- Maintainer (action): approve the first real release before any push to the protected `release` branch, because that push publishes npm versions through OIDC

## Closes

- [#89](https://github.com/moq-dev/demos/issues/89)
