# [S] Prepare active embed packages and @moq/demo-ui for npm publishing

## Goal

Make the shared embed UI package (`@moq/demo-ui`, renamed from `@moq-demos/ui` into the existing `@moq` npm scope) and the four active embed packages (`@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, `@moq/demo-stage`) pack cleanly into self-contained npm tarballs—emitting built JS, `.d.ts`, CSS, `./worker`, and `./vite-plugin-moq-assets` with semver dependencies (no `workspace:*` or raw `.ts` exports)—and prove every tarball in a standalone external consumer test in `just ci`. Explicitly skip retiring `@moq/demo-carla`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Repurpose [#89](https://github.com/moq-dev/demos/issues/89) to publish `@moq/demo-ui` + active embeds (`@moq/demo-{boy,voice,fleet,stage}`) and skip retiring `@moq/demo-carla`, split into staged `[S]` packaging and `[S]` publishing quests (rejected: publishing `@moq/demo-carla` right before retiring it; deferring `@moq/demo-stage`; keeping the `moq.dev` `demos` submodule).

Context:
- Today `shared/ui`, `boy/web`, `voice`, `fleet/web`, and `stage/web` are all `"private": true`, export raw `./src/*.ts` files, and depend on `"@moq-demos/ui": "workspace:*"`.
- `moq-dev` already owns the `@moq` npm scope (`@moq/watch`, `@moq/publish`, `@moq/net`), whereas `@moq-demos` does not exist on npm; `moq-dev/moq.dev/quest/m2/drop-demos-submodule.md` already supports consuming `@moq/demo-ui`.

Implementation guidance:
- **Rename UI package into `@moq` scope:** Rename `shared/ui` from `@moq-demos/ui` to `@moq/demo-ui` across the workspace (`package.json` files, imports, `shared/ui/EMBED.md`, `biome.jsonc`, tests) so every published package shares the existing `@moq` npm org.
- **Build & `exports` surface for all 5 packages (`shared/ui`, `boy/web`, `voice`, `fleet/web`, `stage/web`):**
  - Emit built ESM JS + `.d.ts` declarations + CSS (`./theme.css`, `./embed.css`, inlined component styles) into `dist/` (or package-local library output distinct from standalone dev demo builds) and declare explicit `"files"` and `"exports"` maps matching every entrypoint consumed by `moq.dev`:
    - `@moq/demo-ui`: `.`, `./embed`, `./control`, `./dom`, `./theme.css`, `./embed.css`, `./vite-plugin-moq-assets`, `./test`, `./test-dom`.
    - `@moq/demo-boy`, `@moq/demo-fleet`, `@moq/demo-stage`: `./element`, `./embed`.
    - `@moq/demo-voice`: `.`, `./element`, `./embed`, `./cat`, `./lib`, `./worker`.
  - Ensure `sideEffects` matches the built entry files, `license` / `repository` / `publishConfig: { "access": "public" }` metadata are complete, and `bun pm pack` / `npm pack` rewrites `"workspace:*"` to a clean semver range on `@moq/demo-ui` (keep `"private": true` until the publish quest or remove it only once ready, while ensuring local workspace dev/test/build remain fast).
- **Mechanical tarball verification (`just check-pack`):**
  - Pack all 5 tarballs into a temp directory and install them into an isolated consumer project outside the monorepo (no `workspace:*`, no sibling checkout).
  - Verify `tsc --noEmit`, Vite build with `@moq/demo-ui/vite-plugin-moq-assets` (emitting worklets/WASM assets), and a Wrangler dry-run bundling `@moq/demo-voice/worker` from `node_modules`.
  - Wire the pack verification into `just check` (or `just ci`) so future edits cannot break published exports or leak `.ts` / `workspace:*` references.
- Leave `carla/web` untouched (`"private": true`) until `/quest/m2/retire-carla.md` deletes it.

## Related

- [Publish @moq/demo-ui and active @moq/demo-* embeds to npm](/quest/m2/npm-embed-publish.md) - publishes the packaged tarballs and closes #89
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - removes retiring `@moq/demo-carla`
- [#89](https://github.com/moq-dev/demos/issues/89) - tracked by `npm-embed-publish.md`
