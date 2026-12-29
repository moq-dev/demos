# [S] Consolidate @moq-demos/ui CSP asset Vite plugin, package metadata, and submodule embed docs

## Goal

Promote `sites/lib/media.ts`'s `media(...packages)` prebuilt asset hoster into `@moq-demos/ui` (retiring the unused build-only `vite-plugin-libav.ts` and `vite-plugin-worklet.ts` undercut by PR #35), add missing `sideEffects` to `boy/web/package.json`, and document git-submodule consumption (including single-workspace `@moq/*` pinning and CSP `/assets/` hosting) in `shared/ui/EMBED.md`—closing `#27`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Keep git-submodule TypeScript consumption for external host apps (matching `moq-dev/moq.pro`'s decision on `#27`) and focus this quest on unifying Vite asset hosting in `@moq-demos/ui`, fixing package metadata, and documenting the submodule contract in `shared/ui/EMBED.md` (rejected: adding a `rolldown` pre-bundled ESM + `.d.ts` publishing pipeline now). Why: avoids publishing/release ceremony while fixing real cross-embed host friction.

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Replace the obsolete `libav-dev` consolidation step (undercut when PR #35 `9c35b34` deleted `libav-dev` and switched `sites/lib/media.ts` to `media(...packages)` serving prebuilt `@moq/watch`/`@moq/publish` `assets/*` in both dev and build) with promoting `media(...packages)` into `@moq-demos/ui/vite-plugin-moq-assets` and retiring the dead `vite-plugin-libav.ts` + `vite-plugin-worklet.ts` exports; hand off `EmbedElement` `url` refusal and shared attribute parsing to the parallel breaking-contract quest [`embed-fail-closed-contract.md`](/quest/m2/embed-fail-closed-contract.md) (rejected: keeping dead `vite-plugin-libav.ts` alongside `sites/lib/media.ts`; implementing `pathAttribute` here only for `embed-fail-closed-contract.md` to immediately delete it). Why: eliminates conflicting/build-only asset plugins, closes PR #35's flagged `plan_override`, and avoids double-churning `shared/ui/src/embed.ts` and the five demo elements.

Implementation guidance:
- **Vite prebuilt-asset plugin consolidation (`shared/ui/`, `sites/`):**
  - Move `sites/lib/media.ts` (`media(...packages)` and `prebuilt(root, packages)`) and its unit tests (`sites/lib/media.test.ts`) into `@moq-demos/ui` (`shared/ui/src/vite-plugin-moq-assets.ts`, exported as `@moq-demos/ui/vite-plugin-moq-assets`), preserving `createRequire(join(root, "package.json")).resolve(pkg)` resolution from Vite's `config.root` and identical collision detection across packages.
  - Delete the unreferenced `shared/ui/src/vite-plugin-libav.ts` (build-only, broken in `vite dev`) and `shared/ui/src/vite-plugin-worklet.ts` plus their `shared/ui/package.json` exports (and `rolldown` devDependency in `shared/ui/package.json` if nothing else in `shared/ui` imports it).
  - Update `sites/pub/vite.config.ts` and `sites/watch/vite.config.ts` to import `media` from `@moq-demos/ui/vite-plugin-moq-assets` and delete `sites/lib/media.ts` / `sites/lib/media.test.ts`.
- **Package metadata:**
  - Add `"sideEffects": ["./src/element.ts"]` to `boy/web/package.json` (matching `carla/web`, `world/web`, and `pointcloud/web`).
- **Documentation (`shared/ui/EMBED.md`):**
  - Explicitly document submodule consumption for external host repos (`moq.dev`, `moq.pro`, `kixel.ai`), including how a host with its own `moq` git submodule pins `@moq/*` to a single workspace copy so lent `Moq.Connection` instances never cross package boundaries, and how to wire `@moq-demos/ui/vite-plugin-moq-assets` + `assets("/assets/")` under a strict CSP (without `blob:` worklets).
- Verify `just ci` passes across all workspace packages and smoke-check `just pub-dev` / `just watch-dev` `/assets/` serving.

## Closes

- [moq-dev/demos#27](https://github.com/moq-dev/demos/issues/27)

## Related

- [Make @moq-demos/ui EmbedElement fail-closed on lent connections, theme tokens, and attributes](/quest/m2/embed-fail-closed-contract.md) - parallel companion quest hardening `EmbedElement`'s runtime/type contract without file overlap
- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - removes the remaining Solid JSX host-build caveat from `shared/ui/EMBED.md`
