# [XS] Unlist CARLA from demo.moq.dev ahead of moq.dev #505 release

## Goal

Remove CARLA from `gallery/src/demos.ts` (using the temporary `directories.delete("carla")` exception in `gallery/src/demos.test.ts` rather than listing it publicly under `local` / "Run these yourself"), remove `gallery/public/posters/carla.jpg`, and switch `gallery/local-smoke.ts` from CARLA's live badge to another live demo badge (`fleet/status` or `watch` / `bbb.hang`) ahead of `moq-dev/moq.dev#505`, so `moq.dev`'s live `external-links` check stays green when `/carla/` begins redirecting to `/fleet`—while leaving `carla/` and `nixos`'s CARLA services untouched until `retire-carla.md` runs.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` post-`#176` PR audit, superseding `198a8a0` in `#203`):
- ✅ Unlist CARLA from `gallery/src/demos.ts` ahead of `moq-dev/moq.dev#505` with the one-line `directories.delete("carla")` exception in `gallery/src/demos.test.ts` (matching `75d1f9a`) instead of moving CARLA into `local` (which `gallery/src/render.ts:104-106` still advertises publicly under "Run these yourself") or waiting until `#505` fails `moq.dev`'s strict live `external-links` check (`#212`).

Implementation guidance:
- Remove the `carla` entry from `demos` in `gallery/src/demos.ts` and remove `gallery/public/posters/carla.jpg` (do **not** move it into `local`).
- Add the temporary `directories.delete("carla");` exception to `gallery/src/demos.test.ts` (matching `75d1f9a`), to be removed once `retire-carla.md` deletes `carla/`.
- Update `gallery/local-smoke.ts` to test live-badge visibility against an active listed demo (`fleet/status` or `watch`'s `bbb.hang`) instead of `carla`.
- Leave `carla-sim.service` / `carla-worker.service` on `nixos` and `carla/` untouched until [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md) runs after `moq-dev/moq.dev#505` promotes.

Verification when executing:
- Run `just ci` and `just gallery-smoke`.

## Waiting

- moq-dev/moq.dev: the maintainer approves releasing [moq-dev/moq.dev#505](https://github.com/moq-dev/moq.dev/pull/505). They answered "not yet" on 2027-01-01, and CARLA stays listed while production serves it. Land this just before that release. Check: `#505` records the maintainer's approval.

## Closes

- [#212](https://github.com/moq-dev/demos/issues/212)

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes `carla/` and CARLA's poster after `moq-dev/moq.dev#505` lands
