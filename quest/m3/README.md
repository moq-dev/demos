# m3: Client-rendered 3D stage streaming

## Goal

Prove low-bitrate, viewer-rendered 3D streaming over MoQ (`stage/`, `@moq/demo-stage`)—combining dynamic glTF 2.0 actors, baked 3D Gaussian Splat (`.spz`) environments, published camera feeds with optional free-cam unlock, and live MoQ video textures—starting with interactive robotics across multiple engines (MuJoCo and stock headless Godot 4) on a shared wire contract reusable by future 3D virtual production studios (`moq-dev/studio`). Stage v1's Azure `stage/bay` VM was deallocated on 2026-12-31 and downstream `moq.dev` mounting (`moq-dev/moq.dev#460`) is on hold pending a local GPU host. Harden the web renderer/sync/teleop lifecycle and prove cross-engine producer wire/lease parity across MuJoCo, Godot, and TypeScript.
