# [S] Make browser smoke and media tests pass from a fresh nix develop checkout

## Goal

From a fresh checkout with no external `moq` checkout or untracked files, `hang/app`'s `test:media`, `hang/app`'s local `smoke`, and `world/web`'s `smoke` all run and pass cleanly against a pinned `moq-relay` (using `devShells.smoke` for Playwright Chromium once [`slim-nix-shell-and-ci-workflows.md`](/quest/m2/slim-nix-shell-and-ci-workflows.md) moves `PLAYWRIGHT_BROWSERS_PATH` out of the default devShell, with `just world-smoke` building `moq-world` via the default Rust toolchain and launching Chromium via `devShells.smoke`).

## Plan

Three of the four originally reported failures in [#10](https://github.com/moq-dev/demos/issues/10) were already fixed by PR #18 (`db183e6`): `Camera.error` in `hang/app/test/room.tsx:160-175`, `@moq/libav` in `hang/app/package.json:23`, and `WatchBroadcast` metadata + Prejoin selectors in `hang/app/src/room/watch.ts:74-88` / `hang/app/test/smoke.ts:87-159` (verifying `smoke https://hang.live` against prod only requires deploying PR #18 via `just hang-deploy`, not changing the `"Others in this hang"` selector).

Remaining work:
- **Pin `moq-relay` and `moq` CLI in `flake.nix` (`flake.nix:5-11,53-70`):**
  - Add a pinned `moq` flake input (`moq.url = "github:moq-dev/moq";`, locked in `flake.lock` without `nixpkgs.follows` so Nix fetches prebuilt binaries directly from the already-configured `https://nix.moq.dev` substituter) and include both `moq.packages.${pkgs.stdenv.hostPlatform.system}.moq-relay` and `moq.packages.${pkgs.stdenv.hostPlatform.system}.moq` in `shell.packages` and `devShells.smoke.nativeBuildInputs`. This stays compliant with `AGENTS.md` (no git submodule or copied `@moq/*` internals) and puts pinned `moq-relay` and `moq` (needed for `moq auth generate` / `moq auth serve`) on `PATH` in every fresh `nix develop` and `nix develop .#smoke` shell.
- **Fix `world/web/smoke.ts` and its `just` recipe (`world/web/smoke.ts:1,10-11,44-51`, `world/web/README.md:23`, `justfile`):**
  - Spawn `moq-relay` from `PATH` with explicit CLI flags (`--listen`, `--listen-tls-generate localhost`, `--web-http-listen`, `--auth-public=`, `--drain-timeout 0s`, mirroring `hang/app/test/media.browser.ts:65-77`), dropping the dead `demo/relay/localhost.toml` path and `target/debug/moq-relay` lookup.
  - Add a `just world-smoke` recipe in the root `justfile` that builds `moq-world` with `--features openh264` (matching `world/rs/Cargo.toml:15-17`, using the default devShell's Rust/C++ toolchain) before running `bun run --cwd world/web smoke` (invoking `nix develop .#smoke --command` when `PLAYWRIGHT_BROWSERS_PATH` is unset so Chromium is always available without putting it in the default shell), and update the stale `just world smoke` references in `world/web/smoke.ts:1` and `world/web/README.md:23`.
- **Fix `hang/app` test config, auth setup, and local smoke recipes (`hang/app/test/tsconfig.json:3`, `hang/app/dev/room-tokens.ts:24-30`, `hang/dev/justfile`, `justfile`):**
  - Remove the dead `"../../moq/js/common/worklet.d.ts"` entry from `hang/app/test/tsconfig.json:3`.
  - Fix `hang/dev/justfile` (removing the nonexistent `bun run --cwd ../app deps` step and broken `just app dev` / `just dev ...` module calls) so local dev commands work with `moq` and `moq-relay` from `PATH`.
  - Add root `justfile` recipes for `hang/app`'s `test:media` (`just hang-test-media`) and local `smoke` (`just hang-smoke`). The local `smoke` recipe must generate the signing key (`moq auth generate` to `hang/dev/root.jwk` or a temporary key passed via `RELAY_SECRET`), start `moq auth serve`, `moq-relay`, and Vite, wait for readiness, run `bun run --cwd hang/app smoke <local-origin>`, and clean up all spawned processes on exit so `POST /room/<room>/join` never fails with `503 Missing relay signing key` on a fresh checkout.
- **Validation:**
  - Verify `hang/app` `test:media`, `hang/app` local `smoke`, and `world/web` `smoke` all pass from a clean checkout (using `nix develop .#smoke` for Playwright Chromium, plus the default shell's Rust toolchain for `world-smoke`) with no sibling `../moq` directory or untracked files.
  - Keep `just ci` fast and offline (do not add Playwright browser runs to `just ci`).

## Closes

- [#10](https://github.com/moq-dev/demos/issues/10)

## Related

- [Remove Playwright Chromium from default nix develop and slim and cache GitHub Actions](/quest/m2/slim-nix-shell-and-ci-workflows.md) - moves `PLAYWRIGHT_BROWSERS_PATH` out of the default shell into `devShells.smoke`
