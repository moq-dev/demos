# [M] Build moq-pointcloud client-rendered WebGL2/WebGPU viewer

## Goal

A browser custom element (`@moq/demo-pointcloud` in `pointcloud/web`) connects to a MoQ relay, reads the `manifest` track defined in `/quest/m2/pointcloud/README.md`, renders live dynamic 3D point clouds locally on the user's GPU (WebGL2 with optional WebGPU path), and dynamically subscribes/unsubscribes spatial tile and LOD tracks based on the user's camera frustum and distance—displaying a compact HUD showing active tiles, LOD shifts, point rate, and bandwidth saved, and fitting cleanly on `moq.pro` / `moq.dev` / `kixel.ai` front pages.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Render on the user's device and use MoQ to transfer spatial 3D tiles on demand, optimizing for an anonymous solo visitor who can orbit/fly freely immediately and see frustum-driven MoQ subscriptions react in real time.

Implementation guidance:
- Consume published `@moq/net` and `@moq/json` packages in `pointcloud/web`, following the embeddable custom-element + headless controller + shared `moq.pro`/`moq.dev` semantic CSS token contract documented in `shared/ui/EMBED.md` (`<moq-pointcloud url="..." broadcast="pointcloud/warehouse">` plus a compact/borrowed-connection embed mode styled via inherited host tokens with Midnight Tide fallbacks).
- **Client renderer & controls:**
  - Smooth 60 fps orbit/pan/zoom (mouse drag, wheel, touch pinch/drag, optional WASD fly) in WebGL2 (universal browser support, crisp point sprites with distance attenuation and optional depth/height/RGB color modes).
  - Include a clean fallback/offline state when no producer is online and an optional auto-orbit idle camera that hands off smoothly on first pointer drag.
- **Frustum + LOD MoQ subscription manager:**
  - Implement the shared wire contract in `/quest/m2/pointcloud/README.md` (default broadcast `pointcloud/warehouse`, reading explicit `track` names from `manifest`).
  - Project each tile's AABB from the `manifest` against the current camera frustum with hysteresis (small frustum margin + short debounce on unsubscribe) so panning doesn't thrash tracks.
  - Pick `fine` for nearby visible tiles, `coarse` for distant visible tiles, and unsubscribe off-screen tiles once the debounce expires.
  - Decode binary tile groups directly into GPU vertex buffers, dropping superseded groups to stay strictly live.
- **Legible MoQ proof HUD:**
  - Compact overlay (and optional mini top-down frustum map) showing `N / M tiles subscribed`, `coarse vs fine`, points/sec, and live bitrate—making MoQ's pull-on-demand spatial fanout obvious within 5 seconds.
- Cover frustum culling, LOD hysteresis/debounce, binary chunk decoding against the shared wire contract, and track lifecycle cleanup with unit tests in `pointcloud/web`, and wire `check`/`test`/`build` into the root `justfile` and `package.json`.

## Required

- [Standardize embeddable front-page demo surfaces](/quest/m1/front-page-embeds.md) - establishes `shared/ui/EMBED.md` and shared semantic theme tokens

## Related

- [Build moq-pointcloud dynamic LiDAR/RGB-D spatial-tile producer](/quest/m2/pointcloud/producer.md)
