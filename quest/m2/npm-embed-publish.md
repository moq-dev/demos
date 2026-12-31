# [S] Cut and verify the npm embed release

## Goal

After the protected release workflow is merged, publish the first real versions of `@moq/demo-ui`, `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, and `@moq/demo-stage`, verify them from a clean external consumer, and hand off the npm migration to downstream hosts.

The implementation PR prepared the OIDC workflow, dry-run gate, exact-tarball consumer checks, Manual-clock tests, and pre-release documentation. The remaining work starts only after that PR is merged.

## Plan

- Once the release is approved and right before cutting it, check each Trusted Publisher with `npm trust list <package>`. They were registered 2026-12-31, and `moq-dev/moq`'s release plan says npm expires one that no OIDC exchange validates within about 48 hours. Register an expired one again with `npm trust github <package> --file release-js.yml --repository moq-dev/demos --environment npm --allow-publish`. Both commands need a maintainer to approve an `npm login` with write access to `@moq`, plus a one-time password; revoke that login afterwards.
- After approval, open a PR from `main` into `release` and merge it: the `Release branch` ruleset accepts no direct push. Then wait for the Release JS workflow to succeed. The five `0.0.0` versions on npm are placeholders, not releases.
- Verify `npm view` and `bun info` for all five packages, including provenance.
- Install the packages from npm in a clean disposable Vite and Wrangler project. Verify one `@moq/net` lockfile resolution, strict TypeScript, Vite and Bun browser bundles, `/assets/` hosting, and the `/voice/token` Worker dry run.
- Update `moq-dev/moq.dev#455`, `moq-dev/moq.dev#460`, and `drop-demos-submodule` with the package mapping and Voice integration details. `@moq/demo-ui` replaces `@moq-demos/ui`; `@moq/demo-fleet` replaces the unpublished `@moq/demo-carla`, so `#455` lands before or with dropping the submodule; and `@moq/demo-stage` covers `#460`. Voice mounts plain-DOM `<moq-voice full>` from `@moq/demo-voice/element` with `publishAssets("/assets/")`, `watchAssets("/assets/")`, an explicit `url`, and `site-key`, matching the removed legacy `"."` export. Notify `kixel.ai` and `moq.pro` that `@moq-demos/ui` is now `@moq/demo-ui`.

## Waiting

- Maintainer (action): approve the first real release before anything merges into the protected `release` branch, because that publishes npm versions through OIDC

## Closes

- [#89](https://github.com/moq-dev/demos/issues/89)
