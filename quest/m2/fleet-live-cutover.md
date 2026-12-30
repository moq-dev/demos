# [S] Prepare live Fleet deployment, remote smoke, and moq.dev cutover readiness

## Goal

Close the final gap between locally-accepted Godot 4 Fleet (PR #97, closing #21) and a live `fleet` broadcast on `cdn.kixel.ai` mounted on `moq.dev`: add a non-disruptive remote-relay live smoke (`just fleet remote-smoke <url>`), finalize production cloud/GPU-host deployment config and runbook, and verify the live `cdn.kixel.ai` stream so `moq-dev/moq.dev#455` can cut over and unblock CARLA retirement.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Prioritize getting accepted `fleet/` live on `cdn.kixel.ai` and unblocking `moq-dev/moq.dev#455` + `quest/m2/retire-carla.md` (rejected: leaving Fleet local-only).

Context:
- [PR #97](https://github.com/moq-dev/demos/pull/97) passed dual-GPU acceptance (AMD RX 9070 sustains 16 agents / 32 cameras @ 30.0 fps; NVIDIA RTX 3070 Ti passes with `FLEET_ENCODER_PAIRS=2` while sharing the card with live CARLA) and installed `fleet/systemd/fleet-worker.service` + the Nix OCI image (`just fleet image`), but the service has not been deployed live to `cdn.kixel.ai` yet and NVIDIA has not been measured without CARLA.

Implementation guidance:
- **Non-disruptive remote live-relay smoke:** Add `just fleet remote-smoke <url>` (reusing only the shared browser helpers and the `fleet/status`, live camera playback, and takeover/release steps from `fleet/web/smoke.ts`—explicitly excluding `FLEET_RUNTIME` / `loseWorker`, `park`, and `estop`/`respawn` checks, which require a local PID file or disrupt real visitors watching a live relay) so we can verify an already-running `https://cdn.kixel.ai/demo` deployment safely.
- **Production deployment package & runbook:** Document and verify the cloud/Linux GPU-host container + systemd cutover path in `fleet/README.md` (env-file JWT scoping for `publish fleet` / `subscribe viewer/fleet`, `FLEET_ENCODER_PAIRS` guidance, health checks, rollback, and re-measuring NVIDIA solo once CARLA stops; target cloud GPU hosting such as Azure/YC-credit GPU VMs rather than new home-machine hosting).
- **Cutover handoff:** Update `README.md` once the live `fleet` endpoint is publishing and post the verified live endpoint + remote-smoke results on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) so `moq.dev` can swap `<moq-carla>` → `<moq-fleet>` and unblock `/quest/m2/retire-carla.md`.
- Run `just ci` and (on a Linux GPU host) `just fleet smoke`.

## Hosts

- linux - live GPU verification and `just fleet smoke` require a Linux AMD/NVIDIA host

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once live Fleet cuts over on `moq.dev`
- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md) - packages `@moq/demo-fleet` and fixes `#100` (`<main>` shadow landmark) before npm release
- [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) - swaps `<moq-carla>` to `<moq-fleet>` on `moq.dev`
