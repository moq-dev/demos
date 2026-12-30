# m3: Client-rendered 3D stage streaming

## Goal

Prove low-bitrate, viewer-rendered 3D streaming over MoQ (`stage/`, `@moq/demo-stage`)—combining dynamic glTF 2.0 actors, baked 3D Gaussian Splat (`.spz`) environments, published camera feeds with optional free-cam unlock, and live MoQ video textures—starting with interactive robotics across multiple engines (MuJoCo and stock headless Godot 4) on a shared wire contract reusable by future 3D virtual production studios (`moq-dev/studio`), and run a live CPU-only `stage/bay` producer on `cdn.kixel.ai` mounted on `moq.dev`.
