# [M] Rewrite moq-boy emulator loop, bound viewer input, and harden rom.moq.dev Worker

## Goal

Replace `boy/rs`'s custom `Pause`/`Wanted`/`Condvar` + `spawn_blocking` + `std::process::exit` emulation loop with an async `DemandGate` + shared `Inputs` map architecture (matching `world/rs` and `pointcloud/rs`), bound untrusted viewer commands and reset votes, fix `rom.moq.dev` (`boy/web/src/worker.ts`) R2 stream leaks and arbitrary-key serving, and lock the contracts with golden vectors and state-machine/security tests.

## Plan

Settled decisions (2026-12-31, orchestrator `/quest-plan` bug hunt):
- ✅ Rewrite `boy/rs`'s loop onto `DemandGate` + async `clock::interval` + shared `Inputs` map (like `world/rs/src/input.rs`) instead of patching the `Condvar` + bounded `mpsc::channel(64)` + `std::process::exit` stack (rejected: bolting per-track workarounds onto an un-cancellable `spawn_blocking` loop that deadlocks `ViewerFollower` while paused and replays stale queued commands on resume).
- ✅ Enforce a strict `.gb`/`.gbc`/`.nes` extension allowlist and single-segment/safe path decoding in `boy/web/src/worker.ts` (rejected: serving any key in the `ROM` R2 bucket as `application/octet-stream`).

Implementation guidance:
- **`boy/rs` loop rewrite & demand correctness (`boy/rs/src/main.rs`):**
  - Replace `Pause`/`Wanted`/`Condvar`, the two manual monitor tasks, and `std::process::exit` (`main.rs:146-247,307-368,497-508`) with `DemandGate` (from `shared/rs`) and clean cancellation when tracks close (eliminating the 60 FPS spin loop when `video_closed && audio_closed`).
  - Track `was_video_active` symmetrically with `was_audio_active` (`main.rs:344,454-478`) so video unsubscribe→resubscribe while audio stays subscribed calls `video_encoder.discontinuity()` and `video_encoder.force_keyframe()`.
- **`boy/rs` untrusted viewer & reset hardening (`boy/rs/src/{input,main,emulator}.rs`):**
  - Keep `ViewerFollower::default()` (`max_viewers: None`) so crowd-controlled gameplay never locks out a 17th player (preserving `shared/rs/src/viewer.rs:39` and `boy/rs/src/input.rs:359` `a_seventeenth_player_also_controls_the_game`), while enforcing single-segment bounded-length viewer IDs in `accepts()` and setting `config.max_size = Some(...)` in `read_commands` (`input.rs:91,116-149`), matching `world/rs/src/input.rs:160-197`.
  - Replace the bounded `cmd_tx` channel that stalled `Commands::left` while paused with a non-blocking shared `Inputs` state (dropping stale inputs while parked so queued `Reset` commands never execute upon resume).
  - Do not insert invalid controller indices into `status.latency` (`main.rs:384-416` vs `emulator.rs:224-230`), bound/evict `status.latency` entries to active viewers, and add a reset cooldown / per-identity vote cap so anonymous clients cannot Sybil-reset multiplayer NES or reload 1P Game Boy ROMs every frame.
- **`rom.moq.dev` R2 Worker (`boy/web/src/worker.ts:15-46`):**
  - Call `env.ROM.head(key)` for `HEAD` requests instead of `env.ROM.get(key)` (fixes R2 body stream leak and avoids full reads).
  - Safely `decodeURIComponent` and validate `key` (reject malformed percent-escapes, empty segments, `.`/`..`, and any extension outside `.gb`, `.gbc`, `.nes`).
  - Return `Allow: GET, HEAD` on `405`, `ETag: object.httpEtag`, `onlyIf: request.headers` conditional `304 Not Modified` support, and `X-Content-Type-Options: nosniff`.
- **Mechanical proofs:**
  - Add a full test suite for `boy/web/src/worker.ts` covering `HEAD` via `head()`, `405` + `Allow`, extension allowlist, path traversal / malformed percent-encoding, `ETag`/`304`, and `nosniff`.
  - Add cross-language golden vectors verifying `RawCommand` (`boy/web` → `boy/rs`) and `Status` (`boy/rs` → `boy/web`).
  - Add state-machine tests in `boy/rs` covering video-only ↔ audio-only demand transitions (verifying discontinuity + keyframe), clean exit when both tracks close, bounded viewers/frame sizes, invalid controller latency cleanup, and reset cooldown/Sybil bounds.

Verification when executing:
- Run `just ci` and `just boy-smoke`.

## Related

- [Harden shared/rs ExclusiveLease and ViewerFollower invariants](/quest/m2/harden-shared-rs-lease-and-follower.md) - shared `ViewerFollower` and `DemandGate` invariants
- [Migrate Boy web controls to ControlPublisher and fix disconnect trap](/quest/m2/boy-web-controls-and-lifecycle.md) - companion `boy/web` fixes
