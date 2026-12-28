# m2 fleet simulator

## Goal

Build the Godot fleet simulator selected by the engine spike, with a licensed PBR scene, deterministic multi-agent state, a public `moq-video` GPU bridge, anonymous teleoperation, a live embeddable fleet map and grid, demand-driven cameras, and cross-GPU acceptance evidence.

## Plan

- Prove the Godot render-target handoff in the bridge quest first.
- Start the scene and teleoperation work only after that proof passes. The
  cross-GPU acceptance quest is last and gates a user-facing fleet launch.
- Consume published `moq-dev/moq` packages and upstream missing APIs instead of adding local protocol or media copies.
