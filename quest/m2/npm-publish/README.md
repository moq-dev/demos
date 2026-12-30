# Publish @moq/demo-ui, boy, voice, and fleet to npm

## Goal

Build, verify in an isolated external consumer, and publish `@moq/demo-ui` (renamed from `@moq-demos/ui`), `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` to npm with prebuilt ESM JS, `.d.ts`, CSS, Vite plugin, and Cloudflare Worker exports via OIDC Trusted Publishing so `moq.dev` can install versioned npm releases and drop the `demos` git submodule.

Non-goals:
- Changing demo runtime UX or embed behavior.
- Publishing `@moq/demo-carla` (`carla/` is frozen for deletion per `VISION.md`, `AGENTS.md`, and `/quest/m2/retire-carla.md`; sequence `moq-dev/moq.dev#455` (`<moq-carla>` → `<moq-fleet>`) before or alongside `moq.dev` dropping the `demos` submodule).
- Publishing other demos (`stage/`, `pointcloud/`, `hang/`, `world/`).
- Breaking git-submodule consumption for `kixel.ai`/`moq.pro` (keep source `package.json` manifests pointing to `./src/*.ts` and rewrite exports/versions only in the staged `pkg/` output).

## Plan

Decided 2026-12-29 (maintainer, `/quest-import` [#89](https://github.com/moq-dev/demos/issues/89)):
- ✅ Plan an `[L]` epic under `quest/m2/npm-publish/` publishing `@moq/demo-ui` (renamed from `@moq-demos/ui`), `@moq/demo-boy`, `@moq/demo-voice`, and `@moq/demo-fleet` to npm via OIDC—skipping `@moq/demo-carla` and sequencing [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) (`<moq-carla>` → `<moq-fleet>`) before or alongside `moq.dev` dropping the `demos` submodule (rejected: including `@moq/demo-carla` now; brainstorming first; dropping #89; keeping `@moq-demos/ui` in a new npm org; hosted iframe embeds; keeping the `demos` git submodule).

Cross-cutting invariants across the epic:
- **Preserve submodule consumption (`kixel.ai`/`moq.pro`) and fail closed on source directories:** Keep source `package.json` manifests `"private": true` with `./src/*.ts` exports and `workspace:*` sibling references. Strip `private`, rewrite `workspace:*` to semver, and remap `exports`/`sideEffects` to built JS, `.d.ts`, and CSS only inside the staged `pkg/` artifact—so accidental `npm publish` from a source directory fails closed while submodule workspaces stay untouched.
- **Separate `pkg/` library builds from `dist/` app builds:** Invoke library packaging via a dedicated `build:pkg` script (`shared/package.ts`) writing to `pkg/`, leaving `shared/build.sh`'s standalone Vite app builds (`dist/`), `just ci`, and `just *-smoke` intact.
- **Aligned `@moq/*` `dependencies` with single-instance `@moq/net`:** Keep `@moq/*` packages in `dependencies` (matching `moq-dev/moq`) with aligned `^0.22.x` ranges so consumers like `moq.dev` need not declare transitive `@moq/{net,clock,json,signals,auth}` directly, while mechanically verifying single-instance `@moq/net` resolution for lent `Moq.Connection` compatibility.
- **No `@moq/demo-carla`:** Do not build, gate, or publish `carla/web`.

## Related

- [Retire CARLA](/quest/m2/retire-carla.md) - retires `carla/` and `@moq/demo-carla` once `moq-dev/moq.dev#455` switches to `<moq-fleet>`
- [#89](https://github.com/moq-dev/demos/issues/89) - request from `moq.dev` to publish demo packages to npm and drop the `demos` git submodule
