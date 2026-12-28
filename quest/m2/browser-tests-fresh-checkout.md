# [S] Make browser smoke and media tests pass from a fresh nix develop checkout

## Goal

From a fresh `nix develop` checkout with no external `moq` checkout or untracked files, `hang/app`'s `test:media`, `hang/app`'s local `smoke`, and `world/web`'s `smoke` all run and pass cleanly against a pinned `moq-relay`.

## Plan

Three of the four originally reported failures in [#10](https://github.com/moq-dev/demos/issues/10) were already fixed by PR #18 (`db183e6`): `Camera.error` in `hang/app/test/room.tsx:160-175`, `@moq/libav` in `hang/app/package.json:23`, and `WatchBroadcast` metadata + Prejoin selectors in `hang/app/src/room/watch.ts:74-88` / `hang/app/test/smoke.ts:87-159` (verifying `smoke https://hang.live` against prod only requires deploying PR #18 via `just hang-deploy`, not changing the `"Others in this hang"` selector).

Remaining work:
- **Pin `moq-relay` in `flake.nix` (`flake.nix:5-11,53-70`):**
  - Add a pinned `moq` flake input (`moq.url = "github:moq-dev/moq";`, locked in `flake.lock` without `nixpkgs.follows` so Nix fetches prebuilt binaries directly from the already-configured `https://nix.moq.dev` substituter) and include `moq.packages.${pkgs.stdenv.hostPlatform.system}.moq-relay` in both `shell.packages` and `devShells.smoke.nativeBuildInputs`. This stays compliant with `AGENTS.md` (no git submodule or copied `@moq/*` internals) and puts a pinned `moq-relay` on `PATH` in every fresh `nix develop` and `nix develop .#smoke` shell.
- **Fix `world/web/smoke.ts` and its `just` recipe (`world/web/smoke.ts:1,10-11,44-51`, `world/web/README.md:23`, `justfile`):**
  - Spawn `moq-relay` from `PATH` with explicit CLI flags (`--listen`, `--listen-tls-generate localhost`, `--web-http-listen`, `--auth-public=`, `--drain-timeout 0s`, mirroring `hang/app/test/media.browser.ts:65-77`), dropping the dead `demo/relay/localhost.toml` path and `target/debug/moq-relay` lookup.
  - Add a `just world-smoke` recipe in the root `justfile` that builds `moq-world` with `--features openh264` (matching `world/rs/Cargo.toml:15-17`) before running `bun run --cwd world/web smoke`, and update the stale `just world smoke` references in `world/web/smoke.ts:1` and `world/web/README.md:23`.
- **Clean up `hang/app` test config and recipes (`hang/app/test/tsconfig.json:3`, `hang/dev/justfile:16`, `justfile`):**
  - Remove the dead `"../../moq/js/common/worklet.d.ts"` entry from `hang/app/test/tsconfig.json:3`.
  - Check `hang/dev/justfile:16` and add/verify root `justfile` recipes for `hang/app`'s `test:media` and local `smoke` so both run cleanly against `moq-relay` from `PATH`.
- **Validation:**
  - Verify `hang/app` `test:media`, `hang/app` local `smoke`, and `world/web` `smoke` all pass from a clean `nix develop` checkout with no sibling `../moq` directory or untracked files.
  - Keep `just ci` fast and offline (do not add Playwright browser runs to `just ci`).

## Closes

- [#10](https://github.com/moq-dev/demos/issues/10)
