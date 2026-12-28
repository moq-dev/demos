# [M] Add optional 2-4P NES core to MoQ Boy

## Goal

`moq-boy` and `<moq-boy>` optionally run 2–4 player NES ROMs alongside Game Boy (`.gb`/`.gbc`) ROMs on one shared video/audio broadcast, preserving crowd-control anarchy within each controller slot (`P1`, `P2`, etc.) so visitors can compete or co-op together—or test latency solo—using the exact same 8-button controller layout.

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan`):
- ✅ Add a pure-Rust NES core (e.g. `tetanes-core`) inside `moq-boy` dispatching by ROM extension (`.gb`/`.gbc` vs `.nes`), keeping anarchy union semantics per controller slot on one shared screen (rejected: dual-GB link cable in `boytacean`; SNES 16-bit core requiring extra X/Y/L/R UI). Why: NES shares Game Boy's exact 8-button layout (`Up/Down/Left/Right/A/B/Start/Select`), keeps one binary and one protocol, and has crisp 256×240 frames and strong open-source/homebrew 2–4P ROMs.

Implementation guidance:
- **Rust (`boy/rs/`):**
  - Introduce a small `Core` trait behind `emulator.rs` implemented by `GameBoyCore` (`boytacean`, 160×144, 1 controller) and `NesCore` (pure-Rust NES crate such as `tetanes-core`, 256×240, configurable 1–4 controllers via `--controllers` or auto-defaulting to 2 for `.nes`).
  - Keep anarchy (union of held buttons) *per controller slot*: extend viewer commands with an optional `controller` index (default `0`, backward-compatible with existing single-controller clients) and publish `controllers` count + per-slot `inputs` in `status`.
  - Allow `video.rs` to initialize `moq-video` at the active core's native resolution (160×144 for GB, 256×240 for NES; optionally 2× nearest-neighbor upscale for GB so 4:2:0 chroma subsampling stops blurring 1px pixel art).
  - Guard `reset` commands when multiple active viewers are present (cooldown or majority vote) so a single visitor cannot grief an active multiplayer session.
  - Update `boy/web/src/worker.ts` (`rom.moq.dev`) to serve `.nes` content type alongside `.gb`/`.gbc`.
- **Web (`boy/web/`):**
  - When `status.controllers > 1`, show a compact `P1 / P2` (up to `P4`) controller slot selector with live active-player counts per slot, and include the selected `controller` index on outgoing button commands.
  - Add Gamepad API polling (mirroring `carla/web`'s clean gamepad loop) so visitors with a USB/Bluetooth controller can play immediately.
  - Keep single-controller `.gb`/`.gbc` broadcasts completely unchanged in UX and wire compatibility.
- Cover multi-slot anarchy union, disconnect cleanup, reset guard, and backward-compatible command parsing with unit tests in `boy/rs` and `boy/web`.

## Related

- [Standardize embeddable front-page demo surfaces](/quest/m1/front-page-embeds.md)
