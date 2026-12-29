# [S] Promote repo clock, dependency, and embed rules to mechanical checks in just ci

## Goal

Convert prose invariants from `AGENTS.md`, `VISION.md`, and `shared/ui/EMBED.md` into fast, deterministic mechanical checks inside `just check` and `biome.jsonc`: enforce `@moq/clock` (banning raw wall-clock timers) across timed session/control modules in all active web demos, mechanically block `moq` git submodules / local path overrides / internal `@moq/*/src/*` imports, and run one shared `@moq-demos/ui` embed-contract conformance suite across every `@moq/demo-*` package.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Replace prose-only adherence with fast mechanical gates in `just check` and `biome.jsonc` so agents cannot accidentally introduce raw wall-clock timers, `moq` path hacks, or broken embed surfaces.

Implementation guidance:
- **Repo-wide `@moq/clock` enforcement (`biome.jsonc` + timed modules):**
  - Migrate remaining raw `performance.now()`, `Date.now()`, `setTimeout`, and `setInterval` usage in core timed session/control/state logic (e.g., `voice/src/session.ts`, `stage/web/src/{embed,camera,renderer,video,view,teleop-view}.ts`, `sites/lib/try.ts`, and any remaining non-retiring demo controllers—skipping `carla/web` since `carla/` is retiring) onto `@moq/clock` so timed logic is testable with `Manual`.
  - Expand `biome.jsonc`'s `noRestrictedGlobals` override (`Date`, `performance`, `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval`) beyond `hang/app/src/room/**/*.ts` to lock in those timed session/control/state paths plus `shared/ui/src/control.ts` (already on `@moq/clock`), keeping pure `requestAnimationFrame`/DOM glue or `carla/web` cleanly scoped where appropriate.
- **Mechanical published-`moq` dependency guard (`just check`):**
  - Add a fast `check-invariants` recipe (run inside `just check`) with unit tests verifying:
    1. No `.gitmodules` or `git ls-files --stage` mode `160000` gitlink pointing to `moq`.
    2. No `package.json` (`file:` / `link:` / relative path) or `Cargo.toml` (`path =`) dependency pointing to a local `moq` checkout.
    3. No source file imports unexported internal `@moq/*/src/*` or `@moq/*/dist/*` paths.
- **Shared `EmbedElement` contract conformance suite (`shared/ui/src/test-dom.ts` + `@moq/demo-*`):**
  - Export a reusable contract helper (e.g., `testEmbedContract(...)`) from `@moq-demos/ui/test-dom` and run it across every embeddable demo package (`boy/web`, `carla/web`, `fleet/web`, `pointcloud/web`, `stage/web`, `voice`, `world/web`) asserting:
    - `./element` registers the custom element and `./embed` imports cleanly without touching DOM.
    - Idle when detached, `paused`, invalid-attribute, or `compact` + offscreen/hidden (dials nothing, releases controls).
    - Borrowed `Moq.Connection` stays frozen/unmutated and own connection stays idle while lent.
    - Inherits host `--color-*`/`--font-*` tokens, falls back to Midnight Tide, and declares zero shadowed `--color-*`/`--font-*` properties.
- **Verification:** Run `just ci` and confirm all new Biome overrides, invariant checks, and shared embed conformance tests pass cleanly (and test that each guard fails when intentionally violated).

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - removes `carla/web` from the embed matrix once CARLA retires
- [Add simulated 3s network drop test to Voice AI](https://github.com/moq-dev/demos/pull/81) - also moves Voice freeze timing onto `@moq/clock`
