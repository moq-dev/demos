# [XS] Fix MoQ Boy A/V clock drift at the source sample rate and frame period

## Goal

Eliminate Game Boy (`+1,189 ppm` / `+4.28 s/hour`) and NES (`+10.5` to `+16 ppm`) A/V clock drift in `moq-boy` at its root cause—declaring the emulator's true APU output sample rate and pacing frames at nanosecond precision while keeping `moq_audio::encode::Clock::Samples` (never masking drift with `Clock::Host` resampling).

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Fix `boytacean`'s integer-truncated APU divider rate (`4,194,304 / 95 = 44,150.568 Hz` vs nominal `44,100 Hz`, `+1,147 ppm`) and `Core::frame_duration()` microsecond truncation (`16,742 µs` vs `16,742,706 ns`, `+42 ppm`) directly, keeping `Clock::Samples` (rejected: enabling `Clock::Host`, which hides a `+1,189 ppm` root-cause rate mismatch behind dynamic resampling; switching `boytacean` to 48 kHz, where `4,194,304 / 48,000` truncates to `87` = `+4,383 ppm`—native `48 kHz` belongs to M5's `SameBoy`).

Physical budget & baseline:
- **Hardware clocks:** Game Boy Color frame period `70,224 / 4,194,304 s = 16,742,706 ns` (`59.7275 Hz`), `boytacean` APU divider `floor(4,194,304 / 44,100) = 95` → `44,150.568 Hz` (`739.200` stereo frames/frame = `16,761.905 µs` at nominal `44.1 kHz`). NES NTSC `16,639,267 ns` (`60.0988 Hz`), PAL `19,997,209 ns` (`50.0070 Hz`).
- **Current divergence:** `+19.905 µs/frame` = `+1,189 ppm` = `+4.28 s/hour` on Game Boy; `+58 ms/hour` NTSC / `+38 ms/hour` PAL on NES.
- **Target:** `< 10 ms/hour` (`< 3 ppm` residual integer-Hz rounding if `input_sample_rate` is `u32`, or `0 ppm` if fixed/exact) without dynamic drift resampling.

Implementation guidance:
- Update `boy/rs/src/emulator/game_boy.rs` and `boy/rs/src/emulator/nes.rs` so `frame_duration()` returns exact nanosecond `Duration::from_nanos(...)` values (`16_742_706`, `16_639_267`, `19_997_209`) and `GameBoyCore` reports its true `boytacean` output sample rate (`44_151 Hz`, or exact rational rate if `moq-audio` supports it) instead of `44_100 Hz`.
- Fix the contradictory doc comment in `boy/rs/src/audio.rs:4-6` so it accurately documents `Clock::Samples` with exact source rate + re-anchoring on pause/stall.
- Add a deterministic unit test simulating 1 hour of Game Boy and NES (NTSC + PAL) ticks (`215,019` / `216,356` / `180,025` frames) asserting cumulative audio vs video timestamp divergence stays below `10 ms/hour` (`< 3 ppm`).

Verification when executing:
- Run `just ci` and `just boy-smoke`. Keep only measured/tested drift reduction; no `Clock::Host` workaround.

## Related

- [Eliminate MoQ Boy status/media copy overhead and web churn](/quest/m2/boy-media-status-and-web-hot-path.md) - sibling MoQ Boy hot-path optimization quest
- [Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores](/quest/m5/boy-native-rattle-bin.md) - replaces `boytacean` with `SameBoy` at native `48,000 Hz` in Wave 2
