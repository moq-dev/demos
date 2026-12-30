# [M] Prepare active embed packages and @moq/demo-ui for npm publishing

## Goal

Make the shared embed UI package (`@moq/demo-ui`, renamed from `@moq-demos/ui` into the existing `@moq` npm scope) and the four active embed packages (`@moq/demo-boy`, `@moq/demo-voice`, `@moq/demo-fleet`, `@moq/demo-stage`) pack cleanly into self-contained npm tarballs—emitting prebuilt ESM JS, `.d.ts`, CSS, `./worker`, and `./vite-plugin-moq-assets` into `pkg/` without breaking standalone `dist/` Vite app builds or git-submodule `./src/*.ts` consumption for `kixel.ai`/`moq.pro`—fix `<moq-fleet>`'s duplicate `<main>` shadow landmark (`#100`) before the first release, eliminate Vite-only import syntax and build-time `import.meta.env` breakage from published outputs, and verify packed tarballs offline in `just ci` (`just check-pack`) plus in an isolated external consumer (`just check-pack-consumer`, wired into post-merge CI and pre-publish). Explicitly skip packaging or publishing retiring `@moq/demo-carla`.

Non-goals: adding `.github/workflows/release-js.yml` or publishing to npm (covered by `/quest/m2/npm-embed-publish.md`), changing demo runtime UX, publishing `@moq/demo-carla` or other demos (`world/`, `pointcloud/`, `hang/`), or breaking git-submodule consumption.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Repurpose [#89](https://github.com/moq-dev/demos/issues/89) to publish `@moq/demo-ui` + active embeds (`@moq/demo-{boy,voice,fleet,stage}`) and skip retiring `@moq/demo-carla`, split into staged packaging and publishing quests (rejected: publishing `@moq/demo-carla` right before retiring it; deferring `@moq/demo-stage`; keeping the `moq.dev` `demos` submodule).

Context:
- Today `shared/ui`, `boy/web`, `voice`, `fleet/web`, and `stage/web` are all `"private": true`, export raw `./src/*.ts` files, and depend on `"@moq-demos/ui": "workspace:*"`.
- `moq-dev` already owns the `@moq` npm scope (`@moq/watch`, `@moq/publish`, `@moq/net`), whereas `@moq-demos` does not exist on npm (`404 Scope not found`), and `shared/invariants/published.ts:55-65` already permits `@moq/demo-*` (`/^@moq\/(?!demo-)/`).
- Verified against `moq-dev/moq.dev`'s `package.json`: `moq.dev` mounts only `demos/shared/ui`, `demos/boy/web`, `demos/carla/web` (swapping to `@moq/demo-fleet` via `moq-dev/moq.dev#455`), and `demos/voice`—not `world/web`. Root `README.md:49` still contains a stale `@moq/demo-world` mention to fix here.

### 1. Rename `@moq-demos/ui` → `@moq/demo-ui` and split internal test helpers

- Rename `shared/ui/package.json` from `"@moq-demos/ui"` to `"@moq/demo-ui"`, updating every workspace `package.json` (`boy/web`, `carla/web`, `fleet/web`, `voice`, `hang/app`, `pointcloud/web`, `stage/web`, `world/web`, `sites`), all source/test/Vite-config imports (including `sites/{pub,watch}/vite.config.ts`), `shared/invariants/published.test.ts:48`, and docs (`README.md`, `VISION.md`, `shared/README.md`, `shared/ui/EMBED.md`). Apply only the mechanical dependency/import rename to `carla/web` (leaving `carla/web` `"private": true` with no packaging or publishing work), and remove the stale `@moq/demo-world` reference from `README.md:49`.
- **Move Bun/happy-dom test harnesses out of published `@moq/demo-ui` without adding a workspace dependency:** `shared/ui/src/test-dom.ts:12,21-41` registers `@happy-dom/global-registrator` and installs a `Bun.plugin`, and `shared/ui/src/embed-contract.ts:9,259` imports `bun:test` and `@moq/clock/test`. Move `test.ts`, `test-dom.ts`, `embed-contract.ts`, and `embed-contract.isolated.test.ts` into the existing `shared/test/` directory (beside `chromium.ts`, `propagation.ts`, `servers.ts`, and `smoke.ts`) and import them by relative path from internal `*.isolated.test.ts` files (matching how smokes already import `../../shared/test/smoke.ts`). Do **not** add a new workspace dependency to demo `package.json` files (which would break submodule hosts like `kixel.ai`/`moq.pro` that only register `demos/shared/ui` and the demos they use).
  - Remove `./test` and `./test-dom` from `shared/ui/package.json` `exports`, and remove `@happy-dom/global-registrator` from `shared/ui/package.json` `devDependencies`.
  - Add `shared/test/tsconfig.json`, wire `bunx tsc -p shared/test/tsconfig.json` and `bun test --only-failures --isolate shared/test/embed-contract.isolated.test.ts` into `justfile:112-121` (`check-js`, matching `stage/fixtures`), resolve `../ui/src/embed.ts`, `../ui/src/theme.ts`, and `../ui/src/theme.css` by relative path inside `shared/test/`, and update `shared/ui/EMBED.md`'s "Adding a demo" contributor section.
- Add `publint`, `vite`, `@moq/clock`, `@moq/net`, and `@happy-dom/global-registrator` to root `package.json` `devDependencies` (matching existing workspace semver ranges) so root-level `shared/*.ts` and `shared/test/*.ts` resolve cleanly without a `shared/` workspace manifest, and refresh `bun.lock` (`just install`).

### 2. Embed a11y parity before first release (`#100`)

- Replace `<main>` in `fleet/web/src/element.ts:19` with a plain `<div class="board">` (matching PR #85 for `<moq-carla>`), update `main` selectors in `fleet/web/src/style.css:6,95,115`, repoint the existing mount/unmount `querySelector("main")` assertions in `fleet/web/src/element.isolated.test.ts:101-110` to `.board` (so idle `toBeNull()` assertions still prove unmounted state), and add a regression test asserting `<moq-fleet>` renders no `<main>` landmark inside its shadow root.

### 3. Eliminate Vite-only syntax, `import.meta.env` breakage, and extensionless imports in published outputs

- **Add explicit `.ts` extensions to extensionless relative imports** in the five published packages' non-test sources (`shared/ui/src/index.ts:1-3`, `voice/src/*`, `voice/worker/voice.ts:7`, etc.) so `tsc` with `rewriteRelativeImportExtensions: true` rewrites every relative specifier in emitted `.d.ts` files to `.js` and passes strict `NodeNext` resolution.
- **Compile CSS `?inline` and HTML `?raw` at library build time:** Keep `?inline`/`?raw` in source files so Vite app builds, `bun test`, and submodule consumers work unchanged; compile them in Vite library mode into plain JS string literals inside `pkg/`:
  - `shared/ui/src/embed.ts:10` (`./embed.css?inline` flattening `shared/ui/src/embed.css:2`'s `@import "./theme.css"`).
  - `boy/web/src/element.ts:13` (`./ui/styles/index.css?inline` flattening `boy/web/src/ui/styles/index.css:1-6`'s six `@import`s).
  - `fleet/web/src/element.ts:5` (`./style.css?inline`).
  - `stage/web/src/element.ts:4` (`./style.css?inline`) and `stage/web/src/view.ts:7` (`./view.html?raw`). Exclude dev-only `stage/web/src/fixture.ts:11` (`import.meta.glob`) and `stage/web/src/dev.ts` from `stage/web/pkg/`.
  - `voice/src/element.ts:9` (`./stage.css?inline`) and `voice/src/cat.ts:9` (`@moq/demo-ui/theme.css?inline` — bundle this CSS string into `pkg/` rather than externalizing `@moq/demo-ui/theme.css?inline` so zero `?inline` syntax survives).
  - Preserve `@moq/demo-ui`'s direct CSS exports (`"./embed.css": "./embed.css"`, `"./theme.css": "./theme.css"`) by copying both files beside each other into `shared/ui/pkg/` (unlike `moq-dev/moq/js/common/package.ts`, which strips `.css` exports).
- **Replace `?no-inline` mouth SVG imports in `voice/src/cat.ts:10-14`:**
  - The five mouth SVGs in `voice/public/voice/mouth/*.svg` (`big-d.svg`, `big-o.svg`, `rest.svg`, `slit.svg`, `small-o.svg`, 441 B–1.1 KB each) all reuse internal `id="lips"` and `id="inside"`, include `<title>Cat mouth, ...</title>`, and fit within their `200×120` box (`viewBox="0 0 200 120"`). `?no-inline` relies on Vite asset URL emission (non-portable across npm consumers), while `data:image/svg+xml` URIs fail strict `img-src 'self'` CSPs.
  - Switch `voice/src/cat.ts:10-14` to `?raw` imports (supported in Vite app/lib builds and `shared/test`'s `Bun.plugin`, compiled to plain JS strings in `pkg/`). When mounting the cat, strip the leading placeholder comment and `<title>...</title>` (avoiding unintended hover tooltips), scope every `id="..."`, `href="#..."`, and `url(#...)` with a unique per-mount + per-shape prefix, and render each mouth as an inline `<g data-mouth="${shape}" transform="translate(108 265)" visibility="...">` inside the cat's `<svg>` (not a nested `<svg>`, so `voice/src/cat.ts:212`'s `svg { display: block; width: 100%; height: 100% }` cannot stretch mouths to `420×420`; also tighten line 212 to `:host > svg { display: block; width: 100%; height: 100% }` as defense in depth).
  - Keep `voice/public/voice/mouth/*.svg` as the hand-editable source of truth, and update `voice/src/mouth.isolated.test.ts:80-154` to verify all five mouth files exist, all five `<g data-mouth>` elements render with unique non-colliding IDs and zero `<title>` or nested `<svg>` elements, and lip-sync switching (`rest` → `big-d` → `rest`) still passes.
- **Make `@moq/demo-voice` `.` (`voice/src/index.ts`) work cleanly in prebuilt npm ESM:**
  - Keep the `.` export (preserving `voice/src/embed.isolated.test.ts:14` and submodule compatibility), add `url?: string | URL` to `VoiceProps`, and prefer `props.connection`, then `props.url`, falling back to `import.meta.env.PUBLIC_VOICE_PROJECT` / `PUBLIC_VOICE_RELAY_URL` (and `props.siteKey ?? import.meta.env.PUBLIC_TURNSTILE_SITE_KEY`). In source/submodule Vite builds, `PUBLIC_*` continues to work; in `shared/package.ts`'s Vite library build, statically define `import.meta.env.PUBLIC_*` as `undefined` so Vite eliminates the `import.meta.env` branches completely and `pkg/` ships zero `import.meta.env` references.
- **Isolate `./worker`, `./vite-plugin-moq-assets`, and `@moq/demo-stage` types:**
  - `voice/worker/voice.ts:5-7` (`./worker`, outside `voice/src/`, importing `../src/lib.ts`, `@moq/auth`, `@moq/clock`) must emit a strictly Cloudflare-Worker-safe ESM module + `.d.ts` with zero DOM globals (`window`/`document`/`HTMLElement`), zero `node:*` imports, zero Vite syntax, and zero accidental Rollup shared-chunk bleed from `./element`/`./cat`/`./embed` (`@moq/demo-ui`, `@moq/publish`, `@moq/watch`).
  - `shared/ui/src/vite-plugin-moq-assets.ts:1-4` keeps `node:fs`, `node:module`, `node:path`, and `vite` external; declare `"vite": ">=6"` in `shared/ui/package.json` `peerDependencies` with `"peerDependenciesMeta": { "vite": { "optional": true } }` (keeping `vite` in `devDependencies` for tests).
  - Move `"@types/three"` from `devDependencies` to `dependencies` in `stage/web/package.json` so `StageRenderer`'s public `THREE.Scene` / `THREE.PerspectiveCamera` fields (`stage/web/src/renderer.ts:42-43`, re-exported by `@moq/demo-stage/embed`) typecheck cleanly under strict `--skipLibCheck false`.

### 4. Generic library packaging (`shared/package.ts`, `tsconfig.pkg.json`, `build:pkg` → `pkg/`)

Model `shared/package.ts` on `moq-dev/moq/js/common/package.ts`, writing library output to `pkg/` so `shared/build.sh:12-14` (`vite build` → `dist/`) and standalone demo app builds stay completely untouched:

- Add `"pkg"` to `.gitignore` and `"!**/pkg"` to `biome.jsonc`.
- Keep `"private": true` and `./src/*.ts` exports in the five source `package.json` files (`shared/ui`, `boy/web`, `voice`, `fleet/web`, `stage/web`) so git-submodule consumers (`kixel.ai`/`moq.pro`) keep working unchanged and accidental direct `npm publish` from source directories fails closed.
- Add complete npm metadata (`keywords`, `homepage`, `bugs`, `repository` with `directory`, `"license": "(MIT OR Apache-2.0)"`, `"publishConfig": { "access": "public" }`, and `"sideEffects": ["**/*.css"]` on `shared/ui`) plus `"build:pkg": "bun <rel>/shared/package.ts"` to all five source `package.json` files. Add npm-safe package `README.md` files (absolute GitHub/`moq.dev` links, zero relative links or GitHub blob image URLs) for `shared/ui/README.md`, `boy/web/README.md`, `fleet/web/README.md`, and `stage/web/README.md`, and update relative links in `voice/README.md`.
- Target published `exports` surface:
  - `@moq/demo-ui`: `.`, `./embed`, `./control`, `./dom`, `./theme.css`, `./embed.css`, `./vite-plugin-moq-assets`.
  - `@moq/demo-boy`, `@moq/demo-fleet`, `@moq/demo-stage`: `./element`, `./embed`.
  - `@moq/demo-voice`: `.`, `./element`, `./embed`, `./cat`, `./lib`, `./worker`.
- Keep `@moq/*` in `dependencies` with aligned `^0.22.x` ranges across all five packages (matching `moq-dev/moq` so consumers like `moq.dev` need not declare transitive `@moq/{net,clock,json,signals,auth}` directly), and externalize every declared `dependencies`, `peerDependencies`, and `node:*` import (including subpaths, except inlined CSS) in Vite library mode.
- Add `tsconfig.pkg.json` in each of the five packages (`declaration: true`, `declarationMap: true`, `emitDeclarationOnly: true`, `rewriteRelativeImportExtensions: true`, `stripInternal: true`, `outDir: "pkg"`, excluding tests, `smoke.ts`, `latency.ts`, `differential.ts`, `test/`, `boy/web/src/index.ts`, `boy/web/src/worker.ts`, `fleet/web/src/dev.ts`, `stage/web/src/dev.ts`, `stage/web/src/fixture.ts`, and `voice/src/dev.ts`). Align `rootDir` and Vite `build.lib.entry` paths uniformly (especially for `voice/`, where `worker/voice.ts` sits beside `src/`, emitting matching `pkg/src/*.{js,d.ts}` and `pkg/worker/voice.{js,d.ts}` paths).
- In `shared/package.ts`:
  1. Clean `pkg/`, run Vite library build (`formats: ["es"]`, `sourcemap: true`, `target: "esnext"`) and `tsc -p tsconfig.pkg.json`.
  2. Copy `.css` exports (`embed.css`, `theme.css`), package `README.md`, and root `LICENSE-APACHE` + `LICENSE-MIT` into `pkg/`.
  3. Write staged `pkg/package.json`: strip `private`, `devDependencies`, `scripts`; rewrite `exports` to `{ types, default }` (preserving `.css` string exports) and `sideEffects` to built `.js` paths (dropping `"**/*.css"` from `voice/pkg/package.json` since `voice/pkg/` ships no CSS files); rewrite `"workspace:*"` (`@moq/demo-ui`) to `^<workspace-version>` (refusing any private workspace dep without `build:pkg`).
  4. Validate metadata, statically scan every emitted `.js`/`.d.ts` in `pkg/` for leaked Vite queries (`?inline`, `?raw`, `?no-inline`), `import.meta.env`, `import.meta.glob`, undeclared external `@moq/*` imports, and `voice` `./worker` transitive-import isolation, and run `publint` (`level: "warning"`).

### 5. Mechanical tarball verification (`just check-pack` offline vs `just check-pack-consumer` online)

Add `shared/pack-smoke.ts` backing both `just check-pack` and `just check-pack-consumer` (accepting an optional `--tarballs <dir>` flag so `shared/release.ts` can verify the exact tarballs it is about to publish without repacking):

- **`just check-pack` (strictly offline, wired into `just ci`):** Build `pkg/` for all five packages in dependency order (`@moq/demo-ui` first, then `@moq/demo-{boy,voice,fleet,stage}`), pack each via `npm pack <dir>/pkg --json --pack-destination <tmp>`, and assert on every tarball: every declared export target (`.js`, `.d.ts`, `.css`) exists inside the tarball, zero `workspace:*`, zero `private: true`, zero `./test` or `./test-dom` exports, zero raw `.ts` runtime files, `README.md` + `LICENSE-APACHE` + `LICENSE-MIT` present, and `publint` passes with zero warnings/errors.
- **`just check-pack-consumer` (online/cold-install, wired into post-merge CI `.github/workflows/check.yml` and pre-publish—not offline local `just ci`):** Pack all five tarballs, install them into an isolated temp consumer outside the monorepo (`mkdtempSync(join(tmpdir(), ...))`, zero workspace symlinks, `overrides` pinning `@moq/demo-ui` to its `file:` tarball so sibling packages resolve from the tarball rather than npm), and verify:
  - **Strict `NodeNext` declarations (`--skipLibCheck false`, no `vite/client`):** (a) browser entries across all five packages under DOM + ESNext types, (b) `@moq/demo-ui/vite-plugin-moq-assets` under Node + Vite types, and (c) `@moq/demo-voice/worker` and `@moq/demo-voice/lib` under Worker/Fetch globals only (no `HTMLElement`/`document`/`window`).
  - **Vite + non-Vite browser builds:** Vite build using `@moq/demo-ui/vite-plugin-moq-assets` (`media("@moq/watch", "@moq/publish")`), `@moq/demo-ui/{theme.css,embed.css}`, and all browser exports (verifying `/assets/` worklets/WASM emission), plus `bun build --target=browser` proving zero Vite-only syntax survives.
  - **Single-instance `@moq/net` lent-connection check:** assert `@moq/net` resolves once in the consumer's lockfile/`node_modules`, and verify a `Moq.Connection` from the consumer's `@moq/net` is accepted and borrowed cleanly via `el.connection = conn` on `<moq-boy>`, `<moq-voice>`, `<moq-fleet>`, and `<moq-stage>`.
  - **Cloudflare Worker dry-run:** run `wrangler deploy --dry-run` (via `nix develop .#web` or `wrangler` on `PATH`) against a minimal Worker importing `@moq/demo-voice/worker` from `node_modules` and assert zero `node:*`, DOM, `@moq/demo-ui`, `@moq/publish`, or `@moq/watch` references.
- Verify `just ci`, `just check-pack-consumer`, plus `just boy-smoke`, `just voice-smoke`, `just stage-smoke`, and `just sites-smoke` all pass cleanly.

## Closes

- [#100](https://github.com/moq-dev/demos/issues/100)

## Related

- [Publish @moq/demo-ui and active @moq/demo-* embeds to npm](/quest/m2/npm-embed-publish.md) - adds OIDC publishing workflow, publishes all five packages, and closes `#89`
- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - removes retiring `@moq/demo-carla`
- [#89](https://github.com/moq-dev/demos/issues/89) - tracked by `npm-embed-publish.md`
