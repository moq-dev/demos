# [M] Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores

## Goal

Replace the remaining Rust binary shell, media wrappers, and third-party Rust emulator crates (`boytacean`, `tetanes-core`) in `boy/rs` (`main.rs`, `video.rs`, `audio.rs`, `emulator/{game_boy,nes}.rs`, `boy/rs/default.nix`) with a standalone native Rattle binary (`rattle/boy`) linking MIT-licensed C11 `SameBoy` (GB/GBC) and a verified permissively licensed C (or native Rattle) NES core plus OpenH264/Opus encoders via `snek` `[foreign.hosted]` and explicit `imports.axioms`, retiring `boy/rs/` completely.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite review; updated by root-causes & physics-limits plan to supersede 44.1 kHz):
- ✅ Replace Rust `boytacean` with MIT-licensed C11 `SameBoy` (160x144 / 59.7275 Hz / **48 kHz stereo**, superseding the earlier 44.1 kHz note to eliminate the 44.1→48 kHz sinc resampler) linked via `snek`'s `[foreign.hosted]` C sources + verified `imports.axioms`, and leave the exact NES replacement core open until execution—requiring a verified **permissively licensed (MIT/BSD/Apache-2.0/ISC) C core** (or a lean native Rattle 6502+PPU+APU core if no permissive C core meets NTSC/PAL, 1–4 Four Score controllers, concurrent opposite D-pad, SRAM reset, and mapper requirements) rather than linking LGPL C++ `QuickNES` or GPLv2 `FCEUmm` (rejected: introducing LGPL/GPL copyleft obligations into an MIT/Apache-2.0 binary; keeping Rust `boytacean`/`tetanes-core` behind a Cargo `staticlib`).

Implementation guidance:
- **Standalone native Rattle `rattle/boy` (`rattle/boy/`):**
  - Build on `rattle/boy_core`, `rattle/demos_follower`, `rattle/demos_runtime` (`DemandGate` + shared CLI/env helper), and the native Rattle MoQ client + OpenH264/Opus media producer APIs from [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) and [`moq-dev/moq#15202`](https://github.com/moq-dev/moq/issues/15202).
  - Keep the dedicated video-encoder thread (bounded queue capacity 4, non-blocking frame drops on backpressure, blocking discontinuity marker before parking, resume keyframe cut preserved across drops) using Rattle `std::thread` + `Mutex`/`Condvar`.
  - Pace active frames with `timerfd` (skipping missed ticks and re-anchoring audio on stall, parking via `DemandGate` with zero idle timers) and handle `SIGINT`/`SIGTERM` cleanly via `std::signal::Signals`.
  - Define a tiny C adapter shim (`rattle/boy/native/cores.c`) with explicit `imports.axioms` wrapping pinned MIT-licensed `SameBoy` (C11, configured natively at `48,000 Hz` to eliminate both `boytacean`'s 95-cycle APU truncation and the 44.1→48 kHz sinc resampler) and the verified permissive NES core behind a uniform C interface (`open_rom`, `reset`, `tick`, `write_i420` / borrowed native framebuffer into a reused I420 buffer rather than copying RGBA per frame, `drain_audio_f32` skipping audio mixing/copying when muted, `set_buttons`, `close`). Configure C OpenH264 for pixel art (`FrameDrops::Never`, `MIN_QP = 12`, `BT.709`, and `SCREEN_CONTENT_REAL_TIME` if measured better). Verify every regression invariant ported from `boy/rs/src/emulator/{game_boy,nes}.rs` (GBC 160x144 / 59.7275 Hz / 48 kHz stereo PCM gain & saturation; NES 256x240 / NTSC 60.0988 Hz / PAL 50.0070 Hz / 48 kHz mono/stereo PCM, 1–4 controllers via Four Score, concurrent opposite D-pad, SRAM reset).
- **Nix & workspace cleanup (`boy/rs/default.nix`, `flake.nix`, `justfile`, `quest.toml`):**
  - Replace `boy/rs/default.nix`'s `rustPlatform.buildRustPackage` with a Nix derivation building the native Rattle `moq-boy` binary via `snek` (and update `flake.nix` `.#moq-boy`, the nightly `.#moq-boy` task and `moq-boy-bin` setup in `quest.toml`, and `boy/README.md`).
  - Delete `boy/rs/`, remove `"boy/rs"` from root `Cargo.toml`, and update `justfile` (`boy-start`, `boy-smoke`, `check-rs`, `fuzz-wire`) and `shared/invariants/published.ts`.

Verification when executing:
- Prove `rattle/boy` cleanly (`snek prove --check`, reporting its exact conditional `imports.axioms`), build `.#moq-boy`, and run `just ci` and `just boy-smoke` (exercising live browser playback and input over a private relay for both GB and NES test ROMs).

## Hosts

- linux - proves and builds native `rattle/boy` + `.#moq-boy` and runs `just boy-smoke`

## Waiting

- kixel-ai/snek: [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for `timerfd`/`signalfd`/`epoll`) and [`kixel-ai/snek#869`](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` C source/library linking with verified `imports.axioms`) land and are pinned in `snek.toml`. Check: `gh issue view 930 --repo kixel-ai/snek --json state` and `gh issue view 869 --repo kixel-ai/snek --json state` both report `CLOSED`.
- moq-dev/moq: [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201) (published native Rattle MoQ client runtime) and [`moq-dev/moq#15202`](https://github.com/moq-dev/moq/issues/15202) (non-Rust Rattle/C OpenH264 video and Opus audio producer APIs) land and are consumable without Rust `moq-tokio`/`moq-video`/`moq-audio`. Check: `gh issue view 15201 --repo moq-dev/moq --json state` and `gh issue view 15202 --repo moq-dev/moq --json state` both report `CLOSED`.

## Required

- [Port shared DemandGate and CLI/env startup helpers to native Rattle](/quest/m5/demos-runtime-rattle-helpers.md) - provides shared `DemandGate` and CLI/env validation

## Related

- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - final cleanup once all surviving native Rattle components have landed
