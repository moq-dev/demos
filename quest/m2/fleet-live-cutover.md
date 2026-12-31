# [S] Prepare live Fleet deployment, remote smoke, and moq.dev cutover readiness

## Goal

The repository side of the Fleet cutover is complete. `just fleet remote-smoke <url>` now checks a
running relay without disrupting its supervisor, and the cloud GPU container, systemd unit and
runbook are ready. The remaining work is the outside live deployment and the verified handoff to
`moq-dev/moq.dev#455`.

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

## Waiting

- Maintainer (action): deploy `fleet-container.service` on an approved Azure or YC-credit Linux
  GPU VM with a scoped JWT, then verify `just fleet remote-smoke https://cdn.kixel.ai/demo` and
  post the endpoint and results on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455).
- Maintainer (action): once CARLA is retired from the NVIDIA host, run `just fleet acceptance`
  with Fleet alone and record the new solo NVIDIA encoder measurement before raising
  `FLEET_ENCODER_PAIRS`.

## Hosts

- linux - live GPU verification and `just fleet smoke` require a Linux AMD/NVIDIA host

## Required

- [Add mobile touch controls and narrow-embed layout to @moq/demo-fleet](/quest/m2/fleet-mobile-touch-controls.md) - prevent a mobile driving regression when `moq.dev#455` swaps `<moq-carla>` for `<moq-fleet>`

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once live Fleet cuts over on `moq.dev`
- [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) - swaps `<moq-carla>` to `<moq-fleet>` on `moq.dev`
