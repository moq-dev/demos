# [M] Add anonymous fleet teleoperation and camera demand

## Goal

Let an anonymous visitor take over an eligible robot, drone, or vehicle through a published MoQ relay while camera demand starts only the SD and HD views that active viewers need and releases every idle camera.

## Plan

- Reuse published `moq-net`, `moq-json`, and `moq-video` packages with no local `@moq/*` or Rust protocol copies.
- Define bounded control ownership, disconnect release, rate limits, and a spectator mode for every agent type.
- Map browser demand to the smallest active camera set, preserve an HD plus SD ladder, and park the renderer and encoder when no viewer wants a camera.
- Add unit and integration tests for takeover races, disconnects, demand changes, and an anonymous front-page embed.

## Hosts

- linux - relay and headless worker tests

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
