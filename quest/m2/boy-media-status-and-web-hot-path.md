# [M] Eliminate MoQ Boy status/media copy overhead and web churn

## Goal

Eliminate MoQ Boy's avoidable CPU, allocation, pixel/audio copy, and browser DOM waste across `boy/rs`, `rattle/boy_core`, and `boy/web`—fixing 60 Hz idle `Status` JSON serialization, viewer clone storms, unpaced per-viewer command reads, RGB24→RGBA32 & triple-copy audio round-trips, redundant double-threaded encoding, misconfigured pixel-art OpenH264 defaults, unoptimized dev/smoke builds, and `boy/web` per-rAF gamepad allocations + 1 Hz DOM teardown—verified with `swole` benchmarks and `just boy-smoke`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Replace `boy/rs/src/video.rs`'s redundant `"video-encoder"` OS thread wrapping `moq-video`'s own `"moq-video-encode"` `Sink` thread with a lightweight Tokio task preserving the bounded `mpsc(4)` non-blocking frame-drop and blocking discontinuity semantics (keeping M5's single native OS encoder thread in [`boy-native-rattle-bin.md`](/quest/m5/boy-native-rattle-bin.md), where Rust `Sink` does not exist).
- ✅ Keep crowd-controlled player admission open (`ViewerFollower { max_viewers: None }`, matching `shared/rs/src/viewer.rs:56-57` and `boy/rs/src/input.rs:297`), protecting `moq-boy` by bounding per-viewer CPU/work (frame-coalesced command reads + incremental `Status` updates) and relying on [`demos-follower-bounded-paths.md`](/quest/m2/demos-follower-bounded-paths.md) for announcement-flood protection with post-flood recovery—rather than adding a static player cap that lets idle/hostile viewers lock out active players (rejected: setting a fixed `max_viewers: Some(...)` cap without eviction).
- ✅ Measure OpenH264 pixel-art quality, bitrate, and encode time here first; only file an upstream `moq-dev/moq` issue for an optional `ScreenContentRealTime` content hint with those measured numbers.

Physical budget & baseline:
- **Native frame & pixel traffic (`boy/rs/src/{video,emulator/{game_boy,nes}}.rs`):** GB `160×144 @ 59.7275 Hz` (`69.1 KB` RGB24 → `34.6 KB` I420) currently moves **`288 KB/frame` (`17.2 MB/s`)** due to scalar RGB24→RGBA32 allocation (`92.2 KB`) + RGBA→I420 conversion; NES `256×240 @ 60.0988 Hz` (`122.9 KB` u16 palette → `92.2 KB` I420) moves **`952 KB/frame` (`57.2 MB/s`)** via RGBA expand + `.to_vec()` (`245.8 KB`) + I420 conversion. Every frame also hops 2 serialized OS threads (`"video-encoder"` → `Sink`'s `"moq-video-encode"`). Target: direct borrowed `I420::from_rgb` (GB) / borrowed RGBA or direct palette→I420 LUT (NES) into `Surface::I420`, **1 codec OS thread**, and sharp pixel-art H.264 (`FrameDrops::Never`, `Qp::with_min(12)`, `Color::BT709`, measured bitrate).
- **Audio traffic (`boy/rs/src/{main,audio,emulator/nes}.rs`):** Runs `emu.audio_samples()` (`~3 KB` alloc + conversion) 60×/s even when `!audio.active()` (every unhovered grid tile); NES converts native `48 kHz f32 mono` → `Vec<i16> stereo` → `Vec<u8> LE` → `Vec<f32> stereo` inside `moq-audio` (triple copy + dual-mono 64 kbps Opus). Target: **0 audio allocations/conversions when muted** (`Core::clear_audio()` + `HeadlessMode::NO_AUDIO` if safe across unmute), native `Format::F32` (`Layout::Mono` for NES).
- **Status & command churn (`boy/rs/src/{main,status,input}.rs`, `rattle/boy_core/src/anarchy.rt:110-121, 155, 219-227`):** `main.rs:221` calls `status_publisher.publish(&status)` at `60 Hz` just to poll `poll_refresh()`, running full `serde_json` + diff `60×/s` even when 59/60 frames are unchanged; `Status::update_buttons` clears and clones up to 5 `String`s × all `N` viewers on any single press; `Crowd::apply` clones `id` on every update; `input.rs:106-119` reads commands in an unpaced `yield_now()` loop with zero per-viewer pacing. Target: **0 idle status serializations**, **0 heap allocs** updating an existing player in `Crowd::apply`, incremental `Status` updates, and bounded per-viewer command work.
- **Dev/smoke builds (`Cargo.toml:29-30`):** `[profile.dev.package."*"]` omits `opt-level`, running `boytacean`/`tetanes-core`/`yuv`/`rubato`/`kodecs-opus` at `opt-level = 0` (15–30× slower, blowing the `16.64 ms` frame budget). Target: `opt-level = 2` for dev dependencies.
- **Web client (`boy/web/src/{gamepad.ts,ui/state.ts,ui/components/{game-card,controls,stats-panel}.ts}`):** `gamepad.ts:56-79` allocates 2 `Set`s + 3 arrays per `rAF`; 1 Hz `wall_secs` ticks invalidate `players(...)` and trigger `replaceChildren` DOM teardowns across controls, player bar, and stats panel. Target: **0 allocs/rAF** in gamepad polling (8-bit bitmask) and **0 DOM node teardowns** on 1 Hz stats ticks.

Implementation guidance:
- **Emulator & media (`boy/rs/`):**
  - Borrow native pixel slices from `Core` (`I420::from_rgb` for GB; borrowed RGBA→I420 or direct 512-entry palette→I420 LUT from `deck.frame_buffer_raw()` for NES) directly into `Surface::I420`; drop the redundant `"video-encoder"` OS thread for a Tokio task driving `Sink` (verifying bounded `mpsc(4)` backpressure + discontinuity ordering under stress).
  - Configure OpenH264 in `boy/rs/src/video.rs`: `FrameDrops::Never`, `Qp::default().with_min(12)`, `Color::BT709`, and measured pixel-art bitrate; benchmark quality/bitrate/encode-time and file an upstream `moq-dev/moq` issue for an optional `ScreenContentRealTime` hint if the measured gap justifies it.
  - Add `Core::clear_audio()` when `!audio.active()`; feed `Format::F32` (and `Layout::Mono` for NES) directly into `moq-audio`.
  - Add `opt-level = 2` under `[profile.dev.package."*"]` in `Cargo.toml`.
- **Status, Rattle core & input pacing (`boy/rs/`, `rattle/boy_core/`):**
  - Decouple `poll_refresh` from `producer.update` behind a dirty check; update `Status` incrementally instead of clearing and rebuilding all 4 `BTreeMap`s across all `N` viewers.
  - Update `rattle/boy_core/src/anarchy.rt` to check `self.players.get_mut(&id)` before allocating/cloning `id`, re-prove with `snek prove --write`, refresh/upload MIR, and regenerate `mir2rs` outputs.
  - Keep `ViewerFollower { max_viewers: None }` in `boy/rs/src/input.rs` and pace/coalesce per-viewer command reads per frame so a spamming viewer cannot spin a Tokio worker via `yield_now()` or contend on `Inputs`'s mutex faster than the emulator's frame rate.
- **Web (`boy/web/`):**
  - Hoist `STANDARD_BUTTONS` and use an 8-bit bitmask in `gamepad.ts`; memoize `players` slice independently of `stats` and update `stats-panel.ts` text nodes in place.
- **Measurement & hillclimb gate:** Add `swole` benchmarks (`boy/rs/benches/`) covering GB + NES frame-to-I420 + encode + audio + status serialization (`swole sim` / `swole bench`) and verify `just boy-smoke` latency/CPU before and after. Keep only measured gains; revert anything inside noise.

Verification when executing:
- Run `just prove` / `snek upload --check` (if `rattle/boy_core` changed), `just ci`, `just check-pack-consumer`, and `just boy-smoke`.

## Required

- [Fix MoQ Boy A/V clock drift at the source sample rate and frame period](/quest/m2/boy-fix-av-clock-drift.md) - prerequisite A/V drift root-cause fix touching `boy/rs/src/{audio.rs,emulator/{game_boy,nes}.rs}`

## Related

- [Prove bounded waiting paths in rattle/demos_follower with overflow recovery](/quest/m2/demos-follower-bounded-paths.md) - bounds waiting/tracked announcement maps shared with `boy/rs`
- [Harden Wave 1 Rattle proofs, enable MIR interpreter cross-checks, and contain generated Rust](/quest/m5/harden-rattle-wave1-proofs-and-builds.md) - sequenced after this quest so `Crowd::apply` is modified and regenerated once
- [Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores](/quest/m5/boy-native-rattle-bin.md) - Wave 2 carries forward native 48 kHz `f32` audio and direct I420 video
