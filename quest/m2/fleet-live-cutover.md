# [S] Prepare live Fleet deployment, remote smoke, and moq.dev cutover readiness

## Goal

Close the final gap between locally-accepted Godot 4 Fleet (PR #97, closing #21) and a live `fleet` broadcast on `cdn.kixel.ai` mounted on `moq.dev`: fix `<moq-fleet>` embed accessibility parity with `<moq-carla>`, add a remote-relay live smoke (`just fleet remote-smoke <url>`), finalize production cloud/GPU-host deployment config and runbook, and verify the live `cdn.kixel.ai` stream so `moq-dev/moq.dev#455` can cut over and unblock CARLA retirement.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Prioritize getting accepted `fleet/` live on `cdn.kixel.ai` and unblocking `moq-dev/moq.dev#455` + `quest/m2/retire-carla.md` (rejected: leaving Fleet local-only).

Context:
- [PR #97](https://github.com/moq-dev/demos/pull/97) passed dual-GPU acceptance (AMD RX 9070 sustains 16 agents / 32 cameras @ 30.0 fps; NVIDIA RTX 3070 Ti passes with `FLEET_ENCODER_PAIRS=2` while sharing the card with live CARLA) and installed `fleet/systemd/fleet-worker.service` + the Nix OCI image (`just fleet image`), but the service has not been deployed live to `cdn.kixel.ai` yet and NVIDIA has not been measured without CARLA.
- `fleet/web/src/element.ts:21` currently mounts a `<main>` element inside its shadow root, which will trigger duplicate-landmark axe failures on `moq.dev` just like `<moq-carla>` did before [PR #85](https://github.com/moq-dev/demos/pull/85).

Implementation guidance:
- **Embed a11y parity (`#100`):** Replace `<main>` inside `fleet/web/src/element.ts:19` with a plain `<div class="board">` (or `<div class="stage">`), update the `main` selectors in `fleet/web/src/style.css:6,95,115` (matching PR #85's fix for `<moq-carla>`), and add a regression test in `fleet/web/src/element.isolated.test.ts` asserting `<moq-fleet>` renders no `<main>` landmark inside its shadow root; confirm `testEmbedContract` + unit tests pass.
- **Remote live-relay smoke:** Add `just fleet remote-smoke <url>` (reusing `fleet/web/smoke.ts` against an already-running remote relay URL without spawning a local stack) that verifies `fleet/status`, live camera playback, and anonymous takeover/release against a live deployment (such as `https://cdn.kixel.ai/demo`).
- **Production deployment package & runbook:** Document and verify the cloud/Linux GPU-host container + systemd cutover path in `fleet/README.md` (env-file JWT scoping for `publish fleet` / `subscribe viewer/fleet`, `FLEET_ENCODER_PAIRS` guidance, health checks, rollback, and re-measuring NVIDIA solo once CARLA stops; target cloud GPU hosting such as Azure/YC-credit GPU VMs rather than new home-machine hosting).
- **Cutover handoff:** Update `README.md` once the live `fleet` endpoint is publishing and post the verified live endpoint + remote-smoke results on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) so `moq.dev` can swap `<moq-carla>` → `<moq-fleet>` and unblock `/quest/m2/retire-carla.md`.
- Run `just ci` and (on a Linux GPU host) `just fleet smoke`.

## Hosts

- linux - live GPU verification and `just fleet smoke` require a Linux AMD/NVIDIA host

## Closes

- [#100](https://github.com/moq-dev/demos/issues/100)

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once live Fleet cuts over on `moq.dev`
- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md) - packages `@moq/demo-fleet` for npm consumption
- [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) - swaps `<moq-carla>` to `<moq-fleet>` on `moq.dev`
