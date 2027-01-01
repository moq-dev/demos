# [M] Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores

## Goal

Replace the remaining Rust binary shell, media wrappers, and third-party Rust emulator crates (`boytacean`, `tetanes-core`) in `boy/rs` (`main.rs`, `video.rs`, `audio.rs`, `emulator/{game_boy,nes}.rs`, `boy/rs/default.nix`) with a standalone native Rattle binary (`rattle/boy`) linking clean C Game Boy Color and NES emulator cores plus OpenH264/Opus encoders via `snek` `[foreign.hosted]` and explicit `imports.axioms`, retiring `boy/rs/` completely.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Replace Rust `boytacean` and `tetanes-core` with battle-tested C emulator cores (e.g., MIT-licensed `SameBoy` C core for Game Boy / CGB at 160x144 / 59.727 Hz / 44.1 kHz stereo and a clean C NES core such as `QuickNES` or a pinned C libretro NES core at 256x240 / NTSC 60.0988 Hz / PAL 50.0070 Hz / 48 kHz with 1–4 controllers and concurrent D-pad support) linked via `snek`'s `[foreign.hosted]` C sources/libraries + verified `imports.axioms`—eliminating Rust completely while preserving full commercial/homebrew ROM and mapper compatibility (rejected: writing cycle-accurate GBC and NES emulators from scratch in Rattle inside `moq-dev/demos`; keeping Rust `boytacean`/`tetanes-core` behind a Cargo `staticlib`).

Implementation guidance:
- **Standalone native Rattle `rattle/boy` (`rattle/boy/`):**
  - Build on `rattle/boy_core`, `rattle/demos_follower`, and the native Rattle MoQ client + OpenH264/Opus media producer APIs from `moq-dev/moq` (and `moq-dev/kodecs` native Rattle Opus if available).
  - Keep the dedicated video-encoder thread (bounded queue capacity 4, non-blocking frame drops on backpressure, blocking discontinuity marker before parking, resume keyframe cut preserved across drops) using Rattle `std::thread` + `Mutex`/`Condvar`.
  - Pace active frames with `timerfd` (skipping missed ticks and re-anchoring audio on stall, suspending timers completely while parked) and handle `SIGINT`/`SIGTERM` cleanly via `std::signal::Signals`.
  - Define a tiny C adapter shim (`rattle/boy/native/cores.c`) with explicit `imports.axioms` wrapping the pinned C GBC and NES cores behind a uniform C interface (`open_rom`, `reset`, `tick`, `framebuffer_rgba`, `drain_audio_s16`, `set_buttons`, `close`), verifying hardware dimensions, frame durations, concurrent opposite D-pad holds, 1–4 NES controller routing, and audio PCM scaling with the exact regression tests ported from `boy/rs/src/emulator/{game_boy,nes}.rs`.
- **Nix & workspace cleanup (`boy/rs/default.nix`, `flake.nix`, `justfile`):**
  - Replace `boy/rs/default.nix`'s `rustPlatform.buildRustPackage` with a Nix derivation building the native Rattle `moq-boy` binary via `snek` (and update `flake.nix` `.#moq-boy` + `boy/README.md`).
  - Delete `boy/rs/`, remove `"boy/rs"` from root `Cargo.toml`, and update `justfile` (`boy-start`, `boy-smoke`, `check-rs`, `fuzz-wire`) and `shared/invariants/published.ts`.

Verification when executing:
- Prove `rattle/boy` cleanly (`snek prove --check`, reporting its exact conditional `imports.axioms`), build `.#moq-boy`, and run `just ci` and `just boy-smoke` (exercising live browser playback and input over a private relay for both GB and NES test ROMs).

## Hosts

- linux - proves and builds native `rattle/boy` + `.#moq-boy` and runs `just boy-smoke`

## Waiting

- kixel-ai/snek: [kixel-ai/snek#930](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for `timerfd`/`signalfd`/`epoll`) and [kixel-ai/snek#869](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` C source/library linking with verified `imports.axioms`) land and are pinned in `snek.toml`. Check: `gh issue view 930 --repo kixel-ai/snek --json state` and `gh issue view 869 --repo kixel-ai/snek --json state` both report `CLOSED`.
- moq-dev/moq: published native Rattle MoQ client and OpenH264/Opus media producer APIs (replacing Rust `moq-tokio`, `moq-video`, `moq-audio`, `moq-json`, `hang`) are available via `snek.toml` `[external]` or native C headers. Check: `moq-dev/moq` exposes native Rattle client + OpenH264/Opus publishing without Rust `moq-tokio`/`moq-video`/`moq-audio`.

## Required

- [Rewrite MoQ Boy game-loop, input, vote, and status cores in native Rattle](/quest/m5/boy-rattle-core.md) - provides `rattle/boy_core`
- [Rewrite ViewerFollower scheduler core in native Rattle](/quest/m5/viewer-follower-rattle-core.md) - provides `rattle/demos_follower`

## Related

- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - final cleanup once all surviving native Rattle components have landed
