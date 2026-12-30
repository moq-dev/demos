# m2: CI signal repair, Fleet live cutover, npm embed publishing, CARLA retirement, and upstream shim deletions

## Goal

Restore broken CI alerting (`alert.yml`) and deflake post-merge `smoke` CI (`check.yml`), cut accepted Godot 4 Fleet (`fleet/`) live onto `cdn.kixel.ai` and `moq.dev` so CARLA/UE4.26 + its frozen v1 FFI shim and standalone `shared/gpu-bridge` workspace can be deleted, package and publish `@moq/demo-ui` + active `@moq/demo-{boy,voice,fleet,stage}` embeds to npm so `moq.dev` drops the `demos` git submodule, and finish the upstream-gated shim deletions (Voice freeze proxy, OBS recovery loops, Hang `0.23`, and `moq-video` `0.23`).
