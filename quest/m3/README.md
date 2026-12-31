# m3: Client-rendered 3D stage streaming

## Goal

Prove low-bitrate, viewer-rendered 3D streaming over MoQ (`stage/`, `@moq/demo-stage`)—combining dynamic glTF 2.0 actors, baked 3D Gaussian Splat (`.spz`) environments, published camera feeds with optional free-cam unlock, and live MoQ video textures—starting with interactive robotics across multiple engines (MuJoCo and stock headless Godot 4) on a shared wire contract reusable by future 3D virtual production studios (`moq-dev/studio`). Stage v1 is running live as a CPU-only Azure `stage/bay` producer on `cdn.kixel.ai` (downstream `moq.dev` embed tracked in `moq-dev/moq.dev#460`). Harden the web renderer/sync/teleop lifecycle and prove cross-engine producer wire/lease parity across MuJoCo, Godot, and TypeScript.
