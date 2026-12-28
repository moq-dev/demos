# [M] Add anonymous fleet teleoperation and camera demand

## Goal

Let an anonymous visitor take over an eligible robot, drone, or vehicle through a published MoQ relay while camera demand starts only the SD and HD views that active viewers need and releases every idle camera.

## Plan

- Reuse published `moq-net`, `moq-json`, and `moq-video` packages with no local `@moq/*` or Rust protocol copies.
- Give one visitor an exclusive control lease for an agent, release it on
  disconnect or timeout, and keep every other visitor as a spectator. This is a
  deliberate safety choice over CARLA's shared input averaging.
- Map browser demand to the smallest active camera set, preserve an HD plus SD ladder, and park the renderer and encoder when no viewer wants a camera.
- Add unit and integration tests for takeover races, disconnects, demand changes, and an anonymous front-page embed.
- Reuse the existing CARLA map/grid patterns where they fit and ship an
  embeddable fleet map and grid player from which an anonymous visitor can watch
  and select an agent.

## Hosts

- linux - relay and headless worker tests

## Waiting

- moq-dev/demos: `/quest/m2/fleet/bridge.md` - the camera demand and encoder path must have a
  proven Godot handoff before teleoperation is accepted. Check the bridge quest's
  recorded proof.

## Related

- [Fleet engine spike decision](/docs/fleet-engine-spike.md)
