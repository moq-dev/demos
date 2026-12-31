# [S] Prepare live Fleet deployment, remote smoke, and moq.dev cutover readiness

## Goal

The repository side of the Fleet cutover is complete. `just fleet remote-smoke <url>` now checks a
running relay without disrupting its supervisor, and the GPU container, systemd unit and runbook are
ready. The remaining work is the live deployment on the `nixos` host beside CARLA and the verified
handoff to `moq-dev/moq.dev#455`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Prioritize getting accepted `fleet/` live on `cdn.kixel.ai` and unblocking `moq-dev/moq.dev#455` + `quest/m2/retire-carla.md` (rejected: leaving Fleet local-only).

Decided 2026-12-31 (maintainer, `/quest-run`):
- ✅ Deploy Fleet on the `nixos` host (RTX 3070 Ti) beside live CARLA, as an exception to cloud-only hosting. Keep `FLEET_ENCODER_PAIRS=2`, so 2 of the 16 agents stream video at once, until CARLA retires and a solo test passes. Stop Fleet if `remote-smoke` fails or CARLA suffers (rejected: an Azure `NC8as_T4_v3` VM at about $549/month list price; stopping CARLA first, which darkens `moq.dev`'s demo).

Decided 2026-12-31 (orchestrator, `/quest-run`):
- ✅ Move the solo NVIDIA measurement to `/quest/m2/retire-carla.md`. It needs CARLA gone, and CARLA retires only after this deployment, so it cannot gate this quest.

Deployment on `nixos`:
- Run the Nix unit, `fleet-worker.service`. The container unit maps only AMD devices and has no recorded pass on NVIDIA.
- Compare CARLA's frame rate and the GPU's load over equal windows of at least 5 minutes before and after Fleet starts, with a CARLA camera watched. CARLA already dips to 24 fps alone, so stop Fleet only for a sustained drop. Leave `carla-sim.service` and `carla-worker.service` running.
- Mint a JWT scoped to publish `fleet` and subscribe to `viewer/fleet` only, and keep it in the mode `0600` env file.
- The host allows no agent sessions: deploy over SSH.
- Update the "Production cutover" section of `fleet/README.md`, which still forbids a home host and leaves the service running after a failed check. On `nixos`, a failed `remote-smoke` stops Fleet.

Context:
- [PR #97](https://github.com/moq-dev/demos/pull/97) passed dual-GPU acceptance (AMD RX 9070 sustains 16 agents / 32 cameras @ 30.0 fps; NVIDIA RTX 3070 Ti passes with `FLEET_ENCODER_PAIRS=2` while sharing the card with live CARLA) and installed `fleet/systemd/fleet-worker.service` + the Nix OCI image (`just fleet image`), but the service has not been deployed live to `cdn.kixel.ai` yet and NVIDIA has not been measured without CARLA.

Implementation guidance:
- **Cutover handoff:** Update `README.md` once the live `fleet` endpoint is publishing and post the verified live endpoint + remote-smoke results on [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) so `moq.dev` can swap `<moq-carla>` → `<moq-fleet>` and unblock `/quest/m2/retire-carla.md`.
- Run `just ci` and (on a Linux GPU host) `just fleet smoke`.

## Hosts

- linux - live GPU verification and `just fleet smoke` require a Linux AMD/NVIDIA host

## Required

- [Add mobile touch controls and narrow-embed layout to @moq/demo-fleet](/quest/m2/fleet-mobile-touch-controls.md) - prevent a mobile driving regression when `moq.dev#455` swaps `<moq-carla>` for `<moq-fleet>`

## Related

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - unblocked once live Fleet cuts over on `moq.dev`
- [moq-dev/moq.dev#455](https://github.com/moq-dev/moq.dev/issues/455) - swaps `<moq-carla>` to `<moq-fleet>` on `moq.dev`
