# [S] Harden shared/ui EmbedElement, consolidate Vite plugins, and document submodule embed consumption

## Goal

Fix `EmbedElement` so invalid `url` attributes idle via `refuse("url", true)` instead of throwing uncaught, add a shared `pathAttribute` helper removing repeated `Path.from` refusal boilerplate across demo elements, add missing `sideEffects` to `boy/web/package.json`, fold `sites/lib/media.ts`'s `libav-dev` middleware into `@moq-demos/ui/vite-plugin-libav` + one shared Vite helper, and document git-submodule consumption (including single-workspace `@moq/*` pinning and CSP `/assets/` hosting) in `shared/ui/EMBED.md`—closing `#27`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Keep git-submodule TypeScript consumption for external host apps (matching `moq-dev/moq.pro`'s decision on `#27`) and focus this quest on hardening `EmbedElement`, unifying Vite/libav dev+build plugins in `@moq-demos/ui`, and documenting the submodule contract in `shared/ui/EMBED.md` (rejected: adding a `rolldown` pre-bundled ESM + `.d.ts` publishing pipeline now). Why: avoids publishing/release ceremony while fixing real cross-embed bugs and eliminating per-package Vite/attribute duplication.

Implementation guidance:
- **`shared/ui/src/embed.ts`:**
  - In `attributeChangedCallback` / `set url`, catch invalid URL strings and call `this.refuse("url", true)` (clearing it on valid URL or unset), matching the documented contract in `shared/ui/EMBED.md` ("an attribute holds an invalid value") rather than throwing uncaught from `new URL(value)` (`embed.ts:143`).
  - Add a protected `pathAttribute(name, signal, fallback)` (or `parseAttribute`) helper on `EmbedElement` so `boy/web/src/element.ts`, `world/web/src/element.ts`, and `pointcloud/web/src/element.ts` drop their duplicated `try { Moq.Path.from(...) } finally { this.refuse(...) }` wrappers.
  - Add unit tests in `shared/ui/src/embed.test.ts` verifying invalid `url` attributes idle the element and recover when fixed.
- **Package & Vite plugin consolidation:**
  - Add `"sideEffects": ["./src/element.ts"]` to `boy/web/package.json` (matching `carla/web`, `world/web`, and `pointcloud/web`).
  - Move `sites/lib/media.ts`'s `libav-dev` Vite dev-server middleware into `shared/ui/src/vite-plugin-libav.ts` (so `@moq-demos/ui/vite-plugin-libav` handles both `serve` and `build`) and expose a small `media()` / `demoVite()` preset in `@moq-demos/ui` reused by `sites/` and demo `vite.config.ts` files.
- **Documentation (`shared/ui/EMBED.md`):**
  - Explicitly document submodule consumption for external host repos (`moq.dev`, `moq.pro`, `kixel.ai`), including how a host with its own `moq` git submodule pins `@moq/*` to a single workspace copy so lent `Moq.Connection` instances never cross package boundaries, and how to host `/assets/` under strict CSP.
- Verify `just ci` passes across all workspace packages.

## Closes

- [moq-dev/demos#27](https://github.com/moq-dev/demos/issues/27)

## Related

- [Rewrite @moq/demo-voice with headless VoiceSession and framework-free DOM element](/quest/m2/voice-rewrite.md) - removes the remaining Solid JSX host-build caveat from `shared/ui/EMBED.md`
