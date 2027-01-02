# [XS] Unlist CARLA from demo.moq.dev ahead of moq.dev #505 release

## Goal

Move CARLA from `demos` to `local` in `gallery/src/demos.ts` and switch `gallery/local-smoke.ts` from CARLA's live badge to another live demo badge (`fleet/status` or `watch` / `bbb.hang`) ahead of `moq-dev/moq.dev#505`, so `moq.dev`'s live `external-links` check stays green when `/carla/` begins redirecting to `/fleet`—while leaving `carla/` and `nixos`'s CARLA services untouched until `retire-carla.md` runs.

## Plan

Implementation guidance:
- Move the `carla` entry from `demos` to `local` in `gallery/src/demos.ts` (matching how Stage was unlisted in `#167` while its directory stayed in the repo), keeping `gallery/public/posters/carla.jpg` intact until `retire-carla.md` removes `carla/` completely.
- Update `gallery/local-smoke.ts` to test live-badge visibility against an active listed demo (`fleet/status` or `watch`'s `bbb.hang`) instead of `carla`.
- Update `gallery/src/demos.test.ts` expectations if needed so `demos.json` parity verifies CARLA is no longer publicly listed while `carla/web` remains valid.
- Leave `carla-sim.service` / `carla-worker.service` on `nixos` and `carla/` untouched until [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md) runs after `moq-dev/moq.dev#505` promotes.

Verification when executing:
- Run `just ci` and `just gallery-smoke`.

## Closes

- [#212](https://github.com/moq-dev/demos/issues/212)

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes `carla/` and CARLA's poster after `moq-dev/moq.dev#505` lands
