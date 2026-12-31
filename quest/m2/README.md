# m2: CI signal repair, Fleet mobile & live cutover, npm embed publishing, CARLA retirement, and upstream shim deletions

## Goal

Eliminate the remaining `smoke-hang-media` post-merge flake (`#120`) and skip full CI on doc-only pushes, add mobile touch controls to `@moq/demo-fleet` and cut accepted Godot 4 Fleet (`fleet/`) live onto `cdn.kixel.ai` and `moq.dev` so CARLA/UE4.26 + its frozen v1 FFI shim and standalone `shared/gpu-bridge` workspace can be deleted, finish `@moq/demo-voice` pre-publish cleanup (`#123`) and publish `@moq/demo-ui` + active `@moq/demo-{boy,voice,fleet,stage}` embeds to npm so `moq.dev` drops the `demos` git submodule, and finish the upstream-gated shim deletions (Voice freeze proxy, OBS recovery loops, Hang `0.23`, and `moq-video` `0.23`).
