# [S] Migrate MoQ Boy web session onto Watch.Player

## Goal

Replace `boy/web/src/game.ts`'s manual wiring of eight low-level `@moq/watch` primitives (`Broadcast`, `Video.Source`, `Video.Decoder`, `Video.Renderer`, `Sync`, `Audio.Source`, `Audio.Decoder`, `Audio.Emitter`) with published `Watch.Player` (matching `world/web/src/world.ts`), preserving grid/expanded pixel budgets, off-screen pause, active-only audio playback (only the expanded or hovered game downloads/plays sound, combined with user mute and volume), pipeline latency timestamps, and passing all `boy/web` unit tests and `just ci`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan` interview):
- ✅ Dogfood `Watch.Player` in `boy/web/src/game.ts` (and file upstream `moq-dev/moq` issues if any ergonomics gap surfaces rather than keeping manual 8-object plumbing); leave `carla/web/src/truck.ts` untouched in appliance mode per `VISION.md`.

Implementation guidance:
- **`boy/web/src/game.ts`:**
  - Replace the manually constructed `Broadcast`, `Video.Source`, `Video.Decoder`, `Video.Renderer`, `Sync`, `Audio.Source`, `Audio.Decoder`, and `Audio.Emitter` instances with a single `new Watch.Player({ origin, name, delay: this.delay, video: { target: this.#target, canvas: this.canvas, visible }, audio: { volume: this.volume, muted: audioMuted }, viewer: { viewers: connection.viewers } })` where `audioMuted` combines `this.userMuted` with `!this.active` (matching `#runAudioPaused` so inactive games on the grid never download or play audio simultaneously).
  - Preserve existing public getters/properties used by `boy/web/src/ui/` and `./embed` consumers (or expose `player` cleanly while updating `boy/web/src/ui/` and `boy/web/src/game.test.ts` in the same PR, explicitly keeping tests asserting that inactive tiles stay muted/paused and only the expanded or hovered tile plays sound).
  - Verify whether `Watch.Player`'s `emitter` / `video.visible` handles grid-vs-expanded download gating (`(exp === undefined || exp === sessionId) && visible`) and browser autoplay resume cleanly; if any genuine `Watch.Player` gap remains (such as explicit `enabled` alongside visibility or autoplay-resume), keep the minimal hook and file a focused upstream issue on `moq-dev/moq`.
  - Keep `#timestamps()` reading `player.sync.out.timestamp`, `player.video.out.timestamp`, and `player.renderer.out.timestamp`.
- Verify `bun run --cwd boy/web check`, `bun run --cwd boy/web test`, and `just ci`.

## Related

- [Extract shared demo teleop lease, viewer-follower, and demand primitives](/quest/m2/shared-teleop-primitives.md) - companion cleanup across `boy`, `world`, and `pointcloud`
