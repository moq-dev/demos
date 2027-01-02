# [XS] Update nixos to the LiDAR Fleet after the moq.dev cutover

## Goal

Update Fleet on `nixos` from `8bc85bc` to current `main`, so the live demo has LiDAR, its camera-free robots and the path and proximity overlay.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Track the `nixos` Fleet deployment and npm embed release as an explicit `[XS]` cutover quest ahead of `retire-carla.md` rather than leaving `#174`, `moq-dev/moq.dev#455`, and `retire-carla.md` in an untracked circular wait (rejected: skipping a dedicated cutover quest and only editing `retire-carla.md`).

Decided 2027-01-01 (maintainer, `/quest-run`):
- ✅ Update Fleet on `nixos` at 9am Pacific on 2027-01-02, only if production moq.dev runs `0.3.0` by then. Otherwise ask for a new time after the release. This does not approve the moq.dev release, which the maintainer held the same day.

Context:
- `nixos` has run `8bc85bc` (`#170` and `#173`) since 2027-01-01, and [#174](https://github.com/moq-dev/demos/pull/174) is merged.
- `@moq/demo-fleet` `0.3.0` and its siblings are on npm ([#193](https://github.com/moq-dev/demos/pull/193)), and moq.dev's `main` and staging use it ([moq-dev/moq.dev#497](https://github.com/moq-dev/moq.dev/pull/497)). Production follows in [moq-dev/moq.dev#505](https://github.com/moq-dev/moq.dev/pull/505).
- Update viewers before the worker. The `0.2.0` viewer cannot show the camera-free robots from [#188](https://github.com/moq-dev/demos/pull/188) and can drive them blind, so `nixos` stays on `8bc85bc` until the embeds use `0.3.0` (`fleet/README.md`).
- The `0.3.0` viewer ignores the overlay from [#198](https://github.com/moq-dev/demos/pull/198). Embeds show it after the next release. The gallery runs `main`.

Implementation guidance:
- Once production moq.dev uses `0.3.0`, at a time the maintainer approved, update the engine, simulator and worker on `nixos` together (`fleet/README.md#update-nixos`), keep `FLEET_ENCODER_PAIRS=2`, and compare CARLA's frame rate with the host's load before and after.
- Once `nixos` has LiDAR, add it to Fleet's copy in `gallery/src/demos.ts`, which deploys to demo.moq.dev on merge: switch to **3D LiDAR** to drag-orbit and scroll-zoom, layer **LiDAR overlay** and **Path/Radar** onto the video and map, and scans and overlays are only generated while somebody watches them.
- Delete this quest once `just fleet remote-smoke https://cdn.kixel.ai/demo` passes with LiDAR and **Path/Radar** works on `car-01`. The smoke skips the overlay when the worker does not advertise it.

## Waiting

- Maintainer (action): Approve a time to update Fleet on `nixos` past `8bc85bc`, once production moq.dev uses `0.3.0`. Only 9am Pacific on 2027-01-02 is approved so far.
- moq-dev/moq.dev: production moq.dev uses `@moq/demo-fleet` `0.3.0`, through [moq-dev/moq.dev#505](https://github.com/moq-dev/moq.dev/pull/505), which the maintainer is holding. Check: https://moq.dev/fleet/ returns 200.

## Related

- [Unlist CARLA from demo.moq.dev ahead of moq.dev #505 release](/quest/m2/unlist-carla-from-gallery.md) - clears `moq.dev`'s live `external-links` check before `#505` promotes
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - sequenced after this quest so `nixos` updates to LiDAR Fleet before CARLA retires and solo NVIDIA acceptance runs
