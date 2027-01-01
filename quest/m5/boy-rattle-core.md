# [M] Rewrite MoQ Boy game-loop, input, vote, and status cores in native Rattle

## Goal

Rewrite all pure application state machines in `boy/rs`—crowd-union button arbitration and Sybil-proof reset-vote quorum (`emulator.rs`), viewer command validation and coalescing (`input.rs`), media demand edge transitions and frame-skip detection (`playback.rs`), latency breakdown and monotonic status timestamp clamping (`status.rs`), and frame statistics (`stats.rs`)—into a proven native Rattle crate (`rattle/boy_core`) consumed by `boy/rs` via transitional `mir2rs`, leaving only thin console-core, encoder, and MoQ I/O glue in `boy/rs` ahead of Wave 2's native Rattle binary.

## Plan

Implementation guidance:
- **Native Rattle `rattle/boy_core` (`rattle/boy_core/`):**
  - `playback`: port `Track::{Idle, Start, Playing, Stop}` edge transitions (`update`, `active`), resume/park transition decisions, and overdue-frame skip calculation (determining whether audio must re-anchor after a stall, preserving PR `#177`'s audio re-anchor fix).
  - `input`: port `Button` (8-bit bitmask representation inside the core, avoiding per-frame `BTreeSet` churn), `accepts` viewer-ID bounds (`1..=MAX_ID`, no `'/'`/`'\\'`), `STAGES` (`["received", "decoded", "rendered"]`) timestamp filtering and non-negative finite ms-to-us conversion, safe-integer echo filtering (`sent_ms < 2^53`), per-frame `Batch`/`Change` coalescing (`park`/`resume`/`take`/`record`/`left`), and `MAX_COMMAND` size checks.
  - `anarchy` (from `emulator.rs`): port multi-controller crowd-union button arbitration (`1..=4` controllers), viewer membership tracking, `VOTE_WINDOW` (30 s) expiry and post-reset cooldown, and Sybil-proof reset-vote quorum math (`needed = 1` for single-controller Game Boy, `viewers.len() + unjoined_voters` for multi-controller NES).
  - `status` & `stats`: port `LatencyEntry::breakdown` (`encode`, stage deltas, `input` total), monotonic `StatusPublisher` tick calculation (`max(raw_ms, prev + 1)` with overflow refusal), and frame/encode stats reporting.
- **Proof obligations (64-bit Rattle MIR, zero new axioms):**
  - Panic-freedom across all public functions (`#![never_panics]`).
  - Quorum safety: a reset vote only passes when `votes >= needed`, and an unknown/out-of-range `controller >= controllers` command never leaves stale buttons or latency entries.
  - Monotonic status timestamps: every accepted status publish strictly increases the published millisecond tick (`tick > previous`) and rejects `u64::MAX` overflow cleanly.
  - Bounded latency stages: per-viewer latency breakdown contains at most `STAGES.len() + 2` entries (`encode`, up to 3 stages, `input`) regardless of hostile viewer timestamps.
  - Park cleanliness: parking clears all held buttons, active viewers, votes, and queued input batches while preserving the reset cooldown.
- **Transitional `mir2rs` integration & Nix wiring (`boy/rs/`, `boy/rs/default.nix`, `.github/workflows/check.yml`):**
  - Replace the hand-written logic in `boy/rs/src/{emulator.rs,input.rs,playback.rs,status.rs,stats.rs}` with calls into `mir2rs`-generated `boy_core`, preserving wire JSON compatibility with `boy/wire.json` and `boy/web`.
  - Include the generated `boy_core` crate in `boy/rs/default.nix` (`lib.fileset.unions`) and confirm `.github/workflows/check.yml`'s `boy` path filter covers `rattle/boy_core`.
  - Keep all unit tests (`boy/rs/src/emulator/test.rs`, `boy/rs/src/status/test.rs`, `input.rs`, `playback.rs`, `video.rs`) and `just boy-smoke` passing.

Verification when executing:
- Prove `rattle/boy_core` cleanly (`snek prove --check`), refresh/upload MIR, run `just ci` + `just boy-smoke`, and build `nix build --no-link .#moq-boy` on Linux.

## Hosts

- linux - proves `rattle/boy_core`, runs `just ci` + `just boy-smoke`, and builds `.#moq-boy`

## Required

- [Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle](/quest/m5/bootstrap-snek-workspace.md) - establishes root `snek.toml`, `just check-rattle`, and `mir2rs` build wiring

## Related

- [Rewrite MoQ Boy as a standalone native Rattle binary with C emulator cores](/quest/m5/boy-native-rattle-bin.md) - consumes `rattle/boy_core` directly in the standalone native Rattle binary
