# [XS] Release updated @moq/demo-fleet for the moq.dev cutover

## Goal

Publish `@moq/demo-fleet` `0.3.0` and its changed siblings to npm, then update `nixos` for LiDAR, unblocking [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) and [CARLA retirement](/quest/m2/retire-carla.md).

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Track the `nixos` Fleet deployment and npm embed release as an explicit `[XS]` cutover quest ahead of `retire-carla.md` rather than leaving `#174`, `moq-dev/moq.dev#455`, and `retire-carla.md` in an untracked circular wait (rejected: skipping a dedicated cutover quest and only editing `retire-carla.md`).

Context:
- `nixos` has run `8bc85bc` (`#170` and `#173`) since 2027-01-01, and [#174](https://github.com/moq-dev/demos/pull/174) is merged.
- `main` carries the version bumps: `@moq/demo-ui` `0.2.0`, `@moq/demo-boy` `0.2.2`, `@moq/demo-fleet` `0.3.0`, `@moq/demo-stage` `0.3.0` and `@moq/demo-voice` `0.1.2`.
- Update viewers before the worker. The published `0.2.0` viewer cannot show the camera-free robots from [#188](https://github.com/moq-dev/demos/pull/188) and can drive them blind, so `nixos` stays on `8bc85bc` until this release is published and the embeds use it (`fleet/README.md`).

Implementation guidance:
1. Open the `main` → `release` PR and merge it with a merge commit once the maintainer approves publishing. npm versions are permanent.
2. After `release-js.yml` publishes, comment on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) that the new `@moq/demo-fleet` is on npm, so `moq.dev` can swap `<moq-carla>` for `<moq-fleet>`. Say that `nixos` still runs `8bc85bc`, without LiDAR.
3. Once moq.dev's embed uses `0.3.0` and the maintainer approves, update the engine, simulator and worker on `nixos` together (`fleet/README.md#update-nixos`), keep `FLEET_ENCODER_PAIRS=2`, and, unless CARLA is already retired, compare its frame rate with the host's load before and after. Delete this quest once `just fleet remote-smoke https://cdn.kixel.ai/demo` passes with LiDAR.

## Waiting

- Maintainer (action): Approve merging the `main` → `release` PR, which publishes the versions above. Check: `npm view @moq/demo-fleet version` reports `0.3.0`.
- Maintainer (action): Approve updating Fleet on `nixos` past `8bc85bc` for LiDAR, once the embeds use `0.3.0`.

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once `moq-dev/moq.dev#455` completes the swap to `@moq/demo-fleet`
