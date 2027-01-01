# [XS] Update nixos to the LiDAR Fleet after the moq.dev cutover

## Goal

Update Fleet on `nixos` from `8bc85bc` to current `main`, so the live demo has LiDAR, its camera-free robots and the path and proximity overlay.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Track the `nixos` Fleet deployment and npm embed release as an explicit `[XS]` cutover quest ahead of `retire-carla.md` rather than leaving `#174`, `moq-dev/moq.dev#455`, and `retire-carla.md` in an untracked circular wait (rejected: skipping a dedicated cutover quest and only editing `retire-carla.md`).

Context:
- `nixos` has run `8bc85bc` (`#170` and `#173`) since 2027-01-01, and [#174](https://github.com/moq-dev/demos/pull/174) is merged.
- `@moq/demo-fleet` `0.3.0` and its siblings are on npm ([#193](https://github.com/moq-dev/demos/pull/193)), and [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) tracks moq.dev's swap from `<moq-carla>` to `<moq-fleet>`.
- Update viewers before the worker. The `0.2.0` viewer cannot show the camera-free robots from [#188](https://github.com/moq-dev/demos/pull/188) and can drive them blind, so `nixos` stays on `8bc85bc` until the embeds use `0.3.0` (`fleet/README.md`).
- The `0.3.0` viewer ignores the overlay from [#198](https://github.com/moq-dev/demos/pull/198). Embeds show it after the next release. The gallery runs `main`.

Implementation guidance:
- Once moq.dev's embed uses `0.3.0` and the maintainer approves, update the engine, simulator and worker on `nixos` together (`fleet/README.md#update-nixos`), keep `FLEET_ENCODER_PAIRS=2`, and, unless CARLA is already retired, compare its frame rate with the host's load before and after.
- Delete this quest once `just fleet remote-smoke https://cdn.kixel.ai/demo` passes with LiDAR.

## Waiting

- Maintainer (action): Approve updating Fleet on `nixos` past `8bc85bc` for LiDAR, once the embeds use `0.3.0`.

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once `moq-dev/moq.dev#455` completes the swap to `@moq/demo-fleet`
