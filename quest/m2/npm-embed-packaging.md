# [S] Prepare active embed packages and @moq/demo-ui for npm publishing

## Goal

Make the shared embed UI package (`@moq/demo-ui`, renamed from `@moq-demos/ui` into the existing `@moq` npm scope) and the four active embed packages (`@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, `@moq/demo-stage`) pack cleanly into self-contained npm tarballs—emitting built JS, `.d.ts`, CSS, `./worker`, and `./vite-plugin-moq-assets` with semver dependencies (no `workspace:*` or raw `.ts` exports)—fix `<moq-fleet>`'s duplicate `<main>` shadow landmark (`#100`) before the first release, and verify the packed tarballs offline in `just ci` (with cold-install external-consumer verification in post-merge CI / pre-publish). Explicitly skip packaging or publishing retiring `@moq/demo-carla`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Repurpose [#89](https://github.com/moq-dev/demos/issues/89) to publish `@moq/demo-ui` + active embeds (`@moq/demo-{boy,voice,fleet,stage}`) and skip retiring `@moq/demo-carla`, split into staged `[S]` packaging and `[S]` publishing quests (rejected: publishing `@moq/demo-carla` right before retiring it; deferring `@moq/demo-stage`; keeping the `moq.dev` `demos` submodule).

Context:
- Today `shared/ui`, `boy/web`, `voice`, `fleet/web`, and `stage/web` are all `"private": true`, export raw `./src/*.ts` files, and depend on `"@moq-demos/ui": "workspace:*"`.
- `moq-dev` already owns the `@moq` npm scope (`@moq/watch`, `@moq/publish`, `@moq/net`), whereas `@moq-demos` does not exist on npm; `moq-dev/moq.dev/quest/m2/drop-demos-submodule.md` already supports consuming `@moq/demo-ui`.

Implementation guidance:
- **Rename UI package into `@moq` scope:** Rename `shared/ui` from `@moq-demos/ui` to `@moq/demo-ui` across the workspace (`package.json` files, imports, `shared/ui/EMBED.md`, `biome.jsonc`, tests) so every published package shares the existing `@moq` npm org. Apply only the mechanical dependency/import rename to `carla/web` (so `bun install` and `just ci` stay green while `carla/web` remains `"private": true` with no packaging or publishing work).
- **Embed a11y parity before first release (`#100`):** Replace `<main>` in `fleet/web/src/element.ts:19` with a plain `<div class="board">` (matching PR #85 for `<moq-carla>`), update `main` selectors in `fleet/web/src/style.css:6,95,115`, repoint the existing mount/unmount `querySelector("main")` assertions in `fleet/web/src/element.isolated.test.ts:101-110` to `.board` (so idle `toBeNull()` assertions still prove unmounted state), and add a regression test asserting `<moq-fleet>` renders no `<main>` landmark inside its shadow root.
- **Build & `exports` surface for all 5 packages (`shared/ui`, `boy/web`, `voice`, `fleet/web`, `stage/web`):**
  - Emit built ESM JS + `.d.ts` declarations + CSS (`./theme.css`, `./embed.css`, inlined component styles) into `dist/` (or package-local library output distinct from standalone dev demo builds) and declare explicit `"files"` and `"exports"` maps matching every entrypoint consumed by `moq.dev`:
    - `@moq/demo-ui`: `.`, `./embed`, `./control`, `./dom`, `./theme.css`, `./embed.css`, `./vite-plugin-moq-assets`, `./test`, `./test-dom`. Declare `vite` and `@happy-dom/global-registrator` as optional `peerDependencies` (`peerDependenciesMeta` `optional: true`) so `./vite-plugin-moq-assets` and `./test-dom` resolve cleanly for external consumers without forcing runtime installs on callers that don't use them.
    - `@moq/demo-boy`, `@moq/demo-fleet`, `@moq/demo-stage`: `./element`, `./embed`.
    - `@moq/demo-voice`: `.`, `./element`, `./embed`, `./cat`, `./lib`, `./worker`.
  - Ensure `sideEffects` matches the built entry files, `license` / `repository` / `publishConfig: { "access": "public" }` metadata are complete, and `bun pm pack` / `npm pack` rewrites `"workspace:*"` to a clean semver range on `@moq/demo-ui` (keep `"private": true` until the publish quest or remove it only once ready, while ensuring local workspace dev/test/build remain fast).
- **Mechanical tarball verification (`just check-pack` vs external consumer check):**
  - Keep `just check-pack` in `just check` / `just ci` **strictly offline**: pack all 5 tarballs into a temp directory and assert every declared export exists in the tarball, no `.ts` source files or `"workspace:*"` specifiers leak into published manifests/exports, and every runtime/peer dependency is declared.
  - Add a separate `just check-pack-consumer` recipe (run in post-merge CI / pre-publish, not in offline local `just ci`) that installs all 5 packed tarballs into an isolated temp consumer project outside the monorepo and verifies `tsc --noEmit`, Vite build with `@moq/demo-ui/vite-plugin-moq-assets` (emitting worklets/WASM assets), and a Wrangler dry-run bundling `@moq/demo-voice/worker` from `node_modules`.

## Closes

- [#100](https://github.com/moq-dev/demos/issues/100)

## Related

- [Publish @moq/demo-ui and active @moq/demo-* embeds to npm](/quest/m2/npm-embed-publish.md) - publishes the packaged tarballs and closes #89
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - removes retiring `@moq/demo-carla`
- [#89](https://github.com/moq-dev/demos/issues/89) - tracked by `npm-embed-publish.md`
