# m2: Godot 4 fleet cutover, verification/canary hardening, and upstream-gated cleanups

## Goal

Finish the Godot 4 Forward+ multi-robot, drone, and vehicle fleet teleoperation simulator (`fleet/`) and retire CARLA/UE4.26 + its frozen v1 FFI shim once `moq.dev` cuts over; add preview-URL canary deploys (`hang.live`, `sites/`), unified `just smoke` + post-merge Chromium/real-relay CI, cross-language wire differential fuzzing, lease/FFI/Worker property oracles, and mechanical `just check` / Biome guardrails; ship `moq.watch` OBS Browser Source mode and Voice AI network freeze; and finish the remaining upstream-gated Hang and `moq-video` `0.23` cleanups.
