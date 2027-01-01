# [XS] Deploy polished Fleet to nixos and release updated @moq/demo-fleet for moq.dev cutover

## Goal

Deploy the merged Fleet simulator and worker updates ([#148](https://github.com/moq-dev/demos/pull/148) E-Stop removal, [#170](https://github.com/moq-dev/demos/pull/170) collisions/physics/chase cameras, [#173](https://github.com/moq-dev/demos/pull/173) yard visual overhaul) to `nixos` so [#174](https://github.com/moq-dev/demos/pull/174) (`fleet-minimap-and-ui-redesign.md`) can land safely, then bump and publish `@moq/demo-fleet` (and any changed sibling `@moq/demo-*` packages such as `@moq/demo-ui`) to npm (`> 0.2.0`), unblocking [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) and [CARLA retirement](/quest/m2/retire-carla.md).

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Track the `nixos` Fleet deployment and npm embed release as an explicit `[XS]` cutover quest ahead of `retire-carla.md` rather than leaving `#174`, `moq-dev/moq.dev#455`, and `retire-carla.md` in an untracked circular wait (rejected: skipping a dedicated cutover quest and only editing `retire-carla.md`).

Context:
- `nixos` still runs commit `3497133` (before `#148`, `#170`, and `#173`). Open PR [#174](https://github.com/moq-dev/demos/pull/174) passed review (`10/10`) and is explicitly held until `nixos` runs `#170` so the new minimap matches live vehicle lanes.
- `@moq/demo-fleet` `0.2.0` was already published in [#168](https://github.com/moq-dev/demos/pull/168) *before* `#174`; publishing the polished Fleet UI and any landed `m2` Fleet/HUD fixes requires bumping `@moq/demo-fleet` to `0.3.0` (and bumping `@moq/demo-ui` minor if APIs changed, per `shared/release.ts` and the `bump` skill).

Implementation guidance:
1. Once `nixos` runs `main` (`>= 8bc85bc`) and `just fleet remote-smoke https://cdn.kixel.ai/demo` passes (following `fleet/README.md#update-nixos`), land PR [#174](https://github.com/moq-dev/demos/pull/174) (`fleet-minimap-and-ui-redesign.md`).
2. Bump `fleet/web/package.json` (`@moq/demo-fleet` `0.2.0` → `0.3.0`) and any changed sibling publishable packages (`@moq/demo-ui`, etc.), run `just ci` and `DRY_RUN=true just release-js`, and open the `main` → `release` npm publish PR for maintainer merge approval (note: npm versions are permanent).
3. After `release-js.yml` publishes the new `@moq/demo-fleet` version on npm, comment on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) confirming `nixos` is updated and the new `@moq/demo-fleet` is published so `moq.dev` can swap `<moq-carla>` → `<moq-fleet>` and unblock [retire-carla.md](/quest/m2/retire-carla.md).

## Waiting

- Maintainer (action): Update `~/work/demos-fleet` on `nixos` to `main` (`>= 8bc85bc`, carrying `#148`, `#170`, and `#173`), rebuild `.#fleet`, restart `fleet-worker.service` (`fleet/README.md#update-nixos`), and confirm `just fleet remote-smoke https://cdn.kixel.ai/demo` passes so PR `#174` can land and `@moq/demo-fleet` `0.3.0` can release. Check: `ssh nixos 'git -C ~/work/demos-fleet merge-base --is-ancestor 8bc85bc HEAD'` succeeds and `just fleet remote-smoke https://cdn.kixel.ai/demo` passes.

## Related

- [Build MoQ Fleet minimap, live pilot presence, and Midnight Tide teleop UI](/quest/m2/fleet-minimap-and-ui-redesign.md) - PR `#174`, waiting on `nixos` running `#170`/`#173` before merge
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once `moq-dev/moq.dev#455` completes the swap to `@moq/demo-fleet`
- [Fix NetworkStatsHud telemetry/DOM bugs, CSS layering, and duplicate demo stats](/quest/m2/fix-network-stats-hud.md) - optional to include in the same `@moq/demo-ui`/`@moq/demo-fleet` release if landed first
- [Park Boy and Fleet gamepad rAF loops when idle and fix Fleet touch tap handling](/quest/m2/gate-idle-gamepad-raf-and-fleet-touch.md) - optional to include in the same `@moq/demo-fleet` release if landed first
