# [S] Package and deploy live CPU-only MuJoCo Stage v1 producer to cdn.kixel.ai

## Goal

Ship a reproducible, cloud-hostable CPU-only Stage v1 producer for `stage/bay` (the MuJoCo robotics bay with `--camera-video` wrist camera, coarse/fine GLB + SPZ LODs, and 3D IK/drive teleop) packaged as a pinned Nix/OCI container image with env-file auth, health supervision, and a remote `<moq-stage>` smoke test so Stage runs live on `cdn.kixel.ai` (on cloud CPU infrastructure, never home machines) and unblocks mounting `<moq-stage>` on `moq.dev`.

Non-goal: hosting a second Godot stage on `stage/bay` (if a live Godot stage is hosted later, give it a distinct broadcast name such as `stage/yard`, launcher `--name` support, separate token scope, and its own smoke).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h audit):
- ✅ Package and deploy CPU-only `stage/` live to `cdn.kixel.ai` alongside Fleet live cutover, and track mounting `<moq-stage>` on `moq.dev` via [moq-dev/moq.dev#460](https://github.com/moq-dev/moq.dev/issues/460) (rejected: leaving Stage local-only after +11.6k LoC of v1 implementation).

Context:
- Stage v1 passed end-to-end acceptance ([PR #88](https://github.com/moq-dev/demos/pull/88)) proving 92–94% bitrate savings vs nominal 6 Mbps 1080p30 H.264 (98–99% without video texture), and `stage/mujoco` runs strictly on CPU with no GPU or display while exercising every Stage v1 feature (coarse → fine GLB upgrade, baked SPZ splat environment, live `--camera-video` wrist texture, and arm IK + rover drive teleop).
- Unlike `fleet/`, `stage/` currently has no pinned container image, no production supervisor/env-file JWT launcher, and no remote-relay smoke recipe—so zero external visitors can try it.

Implementation guidance:
- **Reproducible container closure:** Add a pinned Nix/OCI image (following `fleet/build/default.nix`'s container pattern) for `moq-stage-mujoco` publishing `stage/bay` with `--camera-video` (PyAV/libx264 wrist-camera support), plus an offline no-network container sanity check (`just stage image`, matching `just fleet image`).
- **Safe secret handling & supervision:** Load `MOQ_URL` (containing a demo-project JWT scoped to `publish stage/bay` and `subscribe viewer/stage/bay`) from an environment variable or env file—never on command-line argv—and add a restart/backoff entrypoint + demand-parked idle verification (confirming near-zero CPU when no viewer subscribes).
- **Cloud CPU hosting config & runbook:** Document cloud deployment (Azure Container Apps / Azure VM / Cloudflare Containers—never home machines) in `stage/README.md` with resource sizing, token scopes, and rollback steps.
- **Remote smoke & `<moq-stage>` parity check:** Add `just stage-remote-smoke <url>` verifying `<moq-stage>` renders `stage/bay`, upgrades coarse → fine GLB/SPZ assets, plays the MuJoCo wrist video texture, and completes a non-disruptive teleop lease claim/release against a remote relay; also verify `<moq-stage>` emits no duplicate page landmarks (`<main>`/`<footer>`) inside its shadow root.
- Run `just ci`, `just stage-smoke`, and the offline container check; update [moq-dev/moq.dev#460](https://github.com/moq-dev/moq.dev/issues/460) once live on `cdn.kixel.ai`.

## Related

- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md) - packages `@moq/demo-stage` for npm consumption
- [moq-dev/moq.dev#460](https://github.com/moq-dev/moq.dev/issues/460) - mounts live `<moq-stage>` on `moq.dev`
