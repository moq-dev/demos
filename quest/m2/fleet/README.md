# m2 fleet simulator

## Goal

Build the Godot fleet simulator selected by the engine spike, with a licensed PBR scene, deterministic multi-agent state, a public `moq-video` GPU bridge, anonymous teleoperation, demand-driven cameras, and cross-GPU acceptance evidence.

## Plan

- Land the scene, bridge, teleoperation, and acceptance quests independently.
- Keep the bridge and cross-GPU acceptance gates ahead of a user-facing fleet launch.
- Consume published `moq-dev/moq` packages and upstream missing APIs instead of adding local protocol or media copies.
