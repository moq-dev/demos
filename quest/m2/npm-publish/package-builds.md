# [M] Build, verify, and CI-gate npm tarballs for @moq/demo-ui, boy, voice, and fleet

## Goal

Rename `@moq-demos/ui` to `@moq/demo-ui`, move internal Bun/happy-dom test harnesses out of the published UI surface into the private `shared/test` workspace, add a generic library build/pack pipeline (`shared/package.ts`, `build:pkg` → `pkg/`) producing prebuilt ESM JS, `.d.ts`, CSS, Vite plugin, and Cloudflare Worker exports without breaking `dist/` Vite app builds or submodule `./src/*.ts` exports, eliminate Vite-only import syntax and build-time `import.meta.env` from the four published packages, and gate every tarball offline in `just ci` with `publint` and an isolated external-consumer smoke.

Non-goals: adding `.github/workflows/release-js.yml` or publishing to npm (covered by `/quest/m2/npm-publish/release-workflow.md`), changing demo runtime UX, publishing `@moq/demo-carla` or other demos (`stage/`, `pointcloud/`, `hang/`, `world/`), or breaking git-submodule consumption for `kixel.ai`/`moq.pro`.

## Plan

### 1. Rename `@moq-demos/ui` → `@moq/demo-ui`

`@moq-demos` does not exist on npm (`404 Scope not found`), `@moq` exists, and `shared/invariants/published.ts:55-65` already permits `@moq/demo-*` (`/^@moq\/(?!demo-)/`).

- Rename `"name"` in `shared/ui/package.json` from `"@moq-demos/ui"` to `"@moq/demo-ui"`.
- Update every workspace dependency and import across `boy/web/`, `carla/web/`, `fleet/web/`, `voice/`, `hang/app/`, `pointcloud/web/`, `stage/web/`, `world/web/`, `sites/` (including `sites/{pub,watch}/vite.config.ts`), `shared/invariants/published.test.ts:48`, and docs (`README.md`, `VISION.md`, `shared/README.md`, `shared/ui/EMBED.md`).
- Refresh `bun.lock` (`just install`).

### 2. Split internal test helpers out of `@moq/demo-ui`

`shared/ui/package.json:1-35` currently exports `./test` (`src/test.ts`) and `./test-dom` (`src/test-dom.ts:12,21-41`, which registers devDep `@happy-dom/global-registrator`, installs a `Bun.plugin`, and re-exports `src/embed-contract.ts:9,259`, which imports `bun:test` and `@moq/clock/test`).

- Convert the existing `shared/test/` directory (which already holds `chromium.ts`, `propagation.ts`, `servers.ts`, and `smoke.ts` for `just smoke`) into a private workspace package (`"name": "@moq-demos/test"`, `"private": true`), adding `"shared/test"` to root `package.json` `workspaces` and `justfile:112-121` (`check-js`).
- Move `test.ts`, `test-dom.ts`, `embed-contract.ts`, and `embed-contract.isolated.test.ts` from `shared/ui/src/` into `shared/test/` (exporting `./test` and `./test-dom`), and move `@happy-dom/global-registrator` from `shared/ui/package.json` `devDependencies` into `shared/test/package.json`.
- Update `shared/test/` to read `../ui/src/theme.css` and `../ui/src/theme.ts` directly (keeping `shared/invariants/published.ts` clean without adding internal exports to `@moq/demo-ui`), update internal test imports across all demos (`*.isolated.test.ts`, `shared/ui/src/embed.isolated.test.ts`) and `shared/ui/EMBED.md` to import from `@moq-demos/test`, and remove `./test` and `./test-dom` from `shared/ui/package.json` `exports`.

### 3. Eliminate Vite-only import syntax and `import.meta.env` from the published surface

- **Compile CSS `?inline` chains at package build time:** Keep `?inline` in source files so Vite app builds, `bun test`, and submodule consumers work unchanged; compile them in Vite library mode into plain JS string literals inside `pkg/`:
  - `shared/ui/src/embed.ts:10` (`./embed.css?inline` flattening `shared/ui/src/embed.css:2`'s `@import "./theme.css"`).
  - `boy/web/src/element.ts:13` (`./ui/styles/index.css?inline` flattening `boy/web/src/ui/styles/index.css:1-6`'s six `@import`s).
  - `fleet/web/src/element.ts:5` (`./style.css?inline`).
  - `voice/src/element.ts:9` (`./stage.css?inline`).
  - `voice/src/cat.ts:9` (`@moq/demo-ui/theme.css?inline` — bundle this CSS string into `pkg/` rather than externalizing `@moq/demo-ui/theme.css?inline` so zero `?inline` syntax survives).
  - Preserve `@moq/demo-ui`'s direct CSS exports (`"./embed.css": "./embed.css"`, `"./theme.css": "./theme.css"`) by copying both files into `shared/ui/pkg/` (unlike `moq-dev/moq/js/common/package.ts`, which drops `.css` exports).
- **Replace `?no-inline` SVG imports in `voice/src/cat.ts:10-14`:**
  - The five mouth SVGs in `voice/public/voice/mouth/*.svg` (`big-d.svg`, `big-o.svg`, `rest.svg`, `slit.svg`, `small-o.svg`, 441 B–1.1 KB each) all reuse internal `id="lips"` and `id="inside"`. `?no-inline` relies on Vite asset URL emission (non-portable for npm consumers), while `data:image/svg+xml` URIs conflict with strict `img-src 'self'` CSPs.
  - Switch `voice/src/cat.ts:10-14` to `?raw` imports (supported in Vite dev/app/lib builds and `shared/test`'s `Bun.plugin`, and compiled to plain JS strings in `pkg/` with zero Vite query syntax remaining). Render each mouth as a nested inline `<svg data-mouth="${shape}" x="108" y="265" width="200" height="120" viewBox="0 0 200 120">` inside the cat's `<svg>`, rewriting every `id="..."`, `href="#..."`, and `url(#...)` with a unique per-mount + per-shape prefix so the five mouths (and multiple cats on one page) never collide, require zero external fetches, and pass strict CSP without `img-src data:`.
  - Keep `voice/public/voice/mouth/*.svg` as the hand-editable source of truth, and update `voice/src/mouth.isolated.test.ts:80-154` to verify all five mouth files exist, all five inline mouth `<svg data-mouth>` elements render with unique non-colliding IDs, and lip-sync shape switching (`rest` → `big-d` → `rest`) still passes.
- **Drop `@moq/demo-voice`'s `moq.dev`-specific `.` export (`voice/src/index.ts`):**
  - Settled choice: delete `voice/src/index.ts` and remove `"."` from `voice/package.json` `exports` (and `"./src/index.ts"` from `sideEffects`, omitting `"**/*.css"` from staged `voice/pkg/package.json` since `voice/pkg/` ships no CSS files), keeping `./element`, `./embed`, `./cat`, `./lib`, and `./worker`.
  - Rationale: `voice/src/index.ts:8-9,21-25` hardcodes top-level `publishAssets("/assets/")`/`watchAssets("/assets/")` side effects and build-time Vite/Astro `import.meta.env.PUBLIC_VOICE_{PROJECT,RELAY_URL}` + `PUBLIC_TURNSTILE_SITE_KEY` (which evaluate to `undefined` or fail in prebuilt npm ESM). Every other embeddable demo exports only `./element` and `./embed`, `moq.dev` already decided to replace `<VoiceDemo>` with `<moq-voice full>` via `@moq/demo-voice/element` in its `bump-demos-submodule` prerequisite, and `AGENTS.md` favors deleting dead shims over wrapping them.
  - Update `voice/src/element.isolated.test.ts:165-186` to construct `<moq-voice full>` via `./element` directly (retaining all full-layout, lent-connection, and transcript assertions) and update `voice/README.md` and `shared/ui/EMBED.md`. Keep `voice/src/cat.ts:224-234`'s plain-JS SSR fallback intact until `moq.dev` finishes switching to `<moq-cat>`.
- **Keep `./worker` and `./vite-plugin-moq-assets` cleanly isolated:**
  - `voice/worker/voice.ts:5-7` (`./worker`, outside `voice/src/`, importing `../src/lib`, `@moq/auth`, `@moq/clock`) must emit a strictly Cloudflare-Worker-safe ESM module + `.d.ts` with zero DOM globals (`window`/`document`/`HTMLElement`), zero `node:*` imports, zero Vite syntax, and zero accidental Rollup shared-chunk coupling to `./element`, `./cat`, or `./embed` (`@moq/demo-ui`, `@moq/publish`, `@moq/watch`).
  - `shared/ui/src/vite-plugin-moq-assets.ts:1-4` (`./vite-plugin-moq-assets`) keeps `node:fs`, `node:module`, `node:path`, and `vite` external. Declare `"vite": ">=6"` in `shared/ui/package.json` `peerDependencies` with `"peerDependenciesMeta": { "vite": { "optional": true } }` (retaining `vite` in `devDependencies` for tests) so Vite consumers get typed `Plugin` declarations without forcing browser-only or Worker consumers to install Vite.

### 4. Add `shared/package.ts`, `tsconfig.pkg.json`, and `build:pkg` → `pkg/`

Model `shared/package.ts` on `moq-dev/moq/js/common/package.ts`, outputting to `pkg/` so `shared/build.sh:12-14` (`vite build` → `dist/`) and `boy/web/vite.config.ts:7-16` stay completely untouched:

- Add `"pkg"` to `.gitignore` and `"!**/pkg"` to `biome.jsonc`.
- Add npm package metadata (`keywords`, `homepage`, `bugs`, `repository` with `directory`, `"license": "(MIT OR Apache-2.0)"`, and `"sideEffects": ["**/*.css"]` on `shared/ui`) and `"build:pkg": "bun <rel>/shared/package.ts"` to `shared/ui/package.json`, `boy/web/package.json`, `fleet/web/package.json`, and `voice/package.json`, keeping `"private": true` and `./src/*.ts` exports in those source manifests.
- Add npm-safe package `README.md` files (using absolute links, no relative Markdown links or GitHub blob image URLs) for `shared/ui/README.md`, `boy/web/README.md`, and `fleet/web/README.md`, and replace relative links in `voice/README.md`.
- Add `tsconfig.pkg.json` in each of the four packages with `declaration: true`, `declarationMap: true`, `emitDeclarationOnly: true`, `rewriteRelativeImportExtensions: true`, `stripInternal: true`, and `outDir: "pkg"`, excluding tests, `smoke.ts`, `latency.ts`, `test/`, `boy/web/src/index.ts`, `boy/web/src/worker.ts`, `fleet/web/src/dev.ts`, and `voice/src/dev.ts`. Align `rootDir` with Vite `build.lib.entry` paths uniformly (in particular for `voice/`, where `worker/voice.ts` sits beside `src/`, emit matching `pkg/src/*.{js,d.ts}` and `pkg/worker/voice.{js,d.ts}` paths or normalize both tools to the same relative layout so every `exports` entry maps 1:1 to `.js` and `.d.ts`).
- Keep `@moq/*` in `dependencies` with aligned `^0.22.x` ranges across all four packages (never moving them to `peerDependencies`), and externalize all `dependencies`, `peerDependencies`, and `node:*` imports (including subpaths, except inlined CSS) in Vite library mode.
- In `shared/package.ts`:
  1. Clean `pkg/`, run Vite library build (`formats: ["es"]`, `sourcemap: true`, `target: "esnext"`) and `tsc -p tsconfig.pkg.json`.
  2. Copy `.css` exports (`embed.css`, `theme.css`), package `README.md`, and root `LICENSE-APACHE` + `LICENSE-MIT` into `pkg/`.
  3. Write staged `pkg/package.json`: delete `private`, `devDependencies`, `scripts`; rewrite `exports` to `{ types, default }` (preserving `.css` string exports) and `sideEffects` to `.js` paths; rewrite `"workspace:*"` (`@moq/demo-ui`) to `^<workspace-version>` (refusing any private workspace dependency lacking `build:pkg`).
  4. Validate metadata, statically scan every emitted `.js`/`.d.ts` in `pkg/` for leaked Vite queries (`?inline`, `?raw`, `?no-inline`), `import.meta.env`, undeclared external `@moq/*` imports, and `voice` `./worker` transitive-import isolation, and run `publint` (`level: "warning"`).
- Add `publint` to root `devDependencies` (updating `bun.lock`).

### 5. Offline tarball + isolated external-consumer CI gate (`just check-pkg` in `just ci`)

Add `shared/pack-smoke.ts` and a `just check-pkg` recipe invoked by `just ci` (staying strictly offline inside the default `nix develop` shell):

1. Build `pkg/` for all four packages in dependency order (`@moq/demo-ui` first, then `@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`) and pack each with `npm pack <dir>/pkg --json --pack-destination <tmp>`.
2. Assert every tarball's manifest and file list: zero `workspace:*`, zero `private: true`, zero `./test` or `./test-dom` exports, zero raw `.ts` runtime files, `README.md` + `LICENSE-APACHE` + `LICENSE-MIT` present, and `publint` passes with zero warnings/errors.
3. Install the four tarballs into an isolated temp consumer outside the repo (`mkdtempSync(join(tmpdir(), ...))`, zero workspace symlinks) using `bun install --offline` (against the local Bun cache populated by `just install`, with `overrides` pinning `@moq/demo-ui` to its `file:` tarball so sibling packages resolve from the tarball rather than npm) and verify:
   - **Strict `NodeNext` declarations:** `tsc --module NodeNext --target esnext --strict --skipLibCheck false --noEmit` with zero `vite/client` types installed, verifying: (a) browser entries (`@moq/demo-ui` `.`, `./control`, `./dom`, `./embed`, `@moq/demo-boy/{element,embed}`, `@moq/demo-voice/{element,embed,cat,lib}`, `@moq/demo-fleet/{element,embed}`) under DOM + ESNext types, and (b) `@moq/demo-ui/vite-plugin-moq-assets` under Node + Vite types.
   - **Vite + non-Vite browser builds:** Vite build importing `@moq/demo-ui/{embed,theme.css,embed.css,vite-plugin-moq-assets}` (calling `media("@moq/watch", "@moq/publish")`), `@moq/demo-boy/{element,embed}`, `@moq/demo-voice/{element,embed,cat,lib}`, and `@moq/demo-fleet/{element,embed}`, plus `bun build --target=browser` proving zero Vite-only syntax remains.
   - **Single-instance `@moq/net` lent-connection check:** assert `@moq/net` resolves once in the consumer's `node_modules` / lockfile, and mount `<moq-boy>`, `<moq-voice>`, and `<moq-fleet>` with a `Moq.Connection` constructed from the consumer's `@moq/net` (`el.connection = conn`) to verify lent-connection compatibility with zero duplicate-module mismatch.
   - **Cloudflare Worker build & non-DOM check:** typecheck `@moq/demo-voice/worker` and `@moq/demo-voice/lib` with Worker/Fetch globals only (no `HTMLElement`/`document`/`window`) and bundle `@moq/demo-voice/worker` with a Workers target (`bun build --target=browser` / neutral ESM with `workerd` condition, asserting zero `node:*`, DOM, `@moq/demo-ui`, `@moq/publish`, or `@moq/watch` references), plus run `wrangler deploy --dry-run` whenever `wrangler` is on `PATH` (and verify locally via `nix develop .#web`).
4. Verify `just ci` plus `just boy-smoke`, `just voice-smoke`, and `just sites-smoke` all pass cleanly.

## Related

- [#89](https://github.com/moq-dev/demos/issues/89) - upstream request from `moq.dev` to publish demo packages to npm
- [Retire CARLA](/quest/m2/retire-carla.md) - explains why `@moq/demo-carla` is excluded
