# [S] Guard monotonic snapshot timestamps in boy/web, boy/rs, and stage/mujoco

## Goal

Enforce strictly increasing track-tick timestamps across `boy/web`'s `command` track, `boy/rs`'s `status` track (advancing past `poll_refresh()` and `track.largest()`), and `stage/mujoco`'s `status`/`state` tracks, verified by deterministic same-tick, rollover, refresh, and reconnect regression tests in each suite.

## Plan

Settled triage decision (2026-12-30, [#109](https://github.com/moq-dev/demos/issues/109)):
- Single `[S]` quest covering `boy/web`, `boy/rs`, and `stage/mujoco` rather than an inline `[XS]` fix, three separate quests, or waiting on upstream `moq-json`/`@moq/json` auto-bumping. All three active producers pass raw clock timestamps into `moq-net` `Rule::Strict` tracks and can fail with `StreamError::TimestampMismatch` (`0x39`), while spanning three demos and three languages with distinct `MILLI` deltas, `poll_refresh()`, and `MICRO` + `wrist` semantics.

Core invariant (scoped per producer track generation):
- The next emitted tick on a track must be strictly greater than both the prior emitted tick on that track and any group start already opened on that track (including groups opened by `poll_refresh()`).
- Never clamp timestamps globally across tracks or generations and never silently reorder updates; keep failure logs/errors transparent with exact track generation and prior/largest tick context.

Implementation guidance:

1. **`boy/web` (`boy/web/src/game.ts:346-382`, `boy/web/src/game.isolated.test.ts:116-225`)**
   - `#runCommands` (`boy/web/src/game.ts:364-368`) opens `"command"` at `Moq.Time.Timescale.MILLI` (`deltas: true` default, 256-frame group cap), and `#runCommandTrack` (`boy/web/src/game.ts:381`) passes raw `Moq.Time.Timestamp.now()` to `producer.update(...)`.
   - Pass `Json.next(track, Moq.Time.Timestamp.now())` instead (`@moq/json@0.22.2` exports `Json.next(track, at)`, matching `hang/app/src/room/metadata.ts:320-326`), which bumps `at` strictly past `max(last edit, track.largest().group)` in `track.timescale`.
   - Preserve per-activation fresh track generations in `#runCommands` (`boy/web/src/game.ts:346-369`): because `Json.next` is keyed per `track`, a new `viewerId` / `"command"` track after idle timeout, deactivation, or reconnect automatically starts clean with no leaked tick floor.
   - Add deterministic `Manual`-clock (`@moq/clock/test`, which freezes `Moq.Time.Timestamp.now()`) regression tests in `boy/web/src/game.isolated.test.ts` (near lines 116-225):
     - Send 256+ rapid distinct commands in the same frozen millisecond (yielding microtasks between sends so `#runCommandTrack` flushes each command individually instead of coalescing in signals), proving the 256-frame rollover succeeds with strictly increasing frame/group timestamps and the consumer reads the latest command without `TimestampMismatch`.
     - Disconnect/reconnect (or deactivate/reactivate) after a same-ms burst, verifying the new track generation starts fresh without inheriting the prior track's bumped tick floor.

2. **`boy/rs` (`boy/rs/src/status.rs:48-90`, `boy/rs/src/main.rs:488-518`, `boy/rs/src/status/test.rs`)**
   - `StatusPublisher::new` (`boy/rs/src/status.rs:53-67`) opens `"status"` at `moq_net::Timescale::MILLI` with `Refresh::default().with_ratio(8)`, and `StatusPublisher::publish` (`boy/rs/src/status.rs:73-80`) calls `self.producer.poll_refresh(&kio::Waiter::noop())` immediately before `self.producer.update(status, now())`. In `moq-json-0.22.6`, `poll_refresh()` opens a fresh snapshot group at `at + 1` ms without advancing `Rolling::at`, so an immediate `update()` at raw `now()` (or zero-sleep catch-up frames in `boy/rs/src/main.rs:488-518`) can collide with the refresh group or a 256-frame rollover.
   - Retain a cloned `track: moq_net::track::Producer` (dropped alongside `producer` inside `StatusPublisher` so no handle leaks) and `last_tick: Option<u64>` on `StatusPublisher`.
   - After `poll_refresh()`, compute the tick floor from `prev = max(self.last_tick, self.track.largest().map(|l| l.group))` and select `tick = prev.map_or(Some(raw_ms), |p| p.checked_add(1).map(|next| raw_ms.max(next)))`, validating with `moq_net::Timestamp::from_millis(tick)` and logging a warning on overflow instead of panicking. Only set `self.last_tick = Some(tick)` when `self.producer.update(...)` returns `Ok(Some(_))`, avoiding spurious drift on unchanged `Ok(None)` frames or failed writes. Include `tick`, `self.last_tick`, and `self.track.largest()` in `tracing::warn!` on refresh/publish failure.
   - Factor a deterministic internal helper (e.g., `publish_at(&mut self, status: &Status, raw_ms: u64)` called by `publish`) and add regression tests in `boy/rs/src/status/test.rs` covering:
     - 256+ distinct status updates at a frozen `raw_ms` (crossing the 256-frame rollover and readable via `moq_json::snapshot::Consumer`).
     - Backwards clock step (clock regression) and unchanged-status no-op (`Ok(None)` does not advance `last_tick`).
     - Real `poll_refresh()` trigger via subscriber refresh demand (`ratio = 8`), verifying the immediately following same-ms `update()` advances strictly past `track.largest().group` without `TimestampMismatch`.
     - A fresh `StatusPublisher::new(&mut broadcast)` on a new broadcast generation starting with an independent floor (`last_tick: None`).

3. **`stage/mujoco` (`stage/mujoco/moq_stage_mujoco/producer.py:74-157`, `stage/mujoco/moq_stage_mujoco/__main__.py:122-137`, `stage/mujoco/moq_stage_mujoco/video.py:50-84`, `stage/mujoco/tests/test_demand.py`)**
   - `Publisher.__init__` (`producer.py:74-103`) opens `"state"` and `"status"` at `MICRO` (`1_000_000`), with `deltas=False` on `"status"` (every status change opens a new group), and `Publisher.tick` (`producer.py:105-157`) stamps both `state` (`append_group`/`write_frame` + `wrist.publish`) and `status.update()` from raw `self.catalog.now()`. `__main__.py:123-137` calls `publisher.tick()` before `route.announce()` and again immediately on loop entry with zero sleep (and can sleep `<= 0` after a frame overrun). In addition, `stage/web/src/camera.ts:142` drops `StateFrame`s with `timestampUs <= #timestamp`, so duplicate `state` ticks also drop viewer frames. (`self.manifest` at `producer.py:99` is written once at construction.)
   - Track separate per-instance monotonic microsecond floors (`self._last_state_us: int | None = None` and `self._last_status_us: int | None = None`) on `Publisher` (instance state, never module globals, so a new `Publisher` on reconnect starts clean).
   - Convert `self.catalog.now()` to integer `MICRO` ticks via a helper using `stamp.value` and `stamp.scale` (`stamp.value if stamp.scale == MICRO else stamp.value * MICRO // stamp.scale`, failing closed with `ValueError` when `stamp.scale is None`, `stamp.scale <= 0`, or `stamp.value < 0`, matching `carla/sim/moq_carla_sim/publish.py:216-220`), handling mixed timescales (`MILLI`, `MICRO`, `NANO`) without `timedelta` range/rounding pitfalls.
   - Use the guarded `state_us` consistently for the keyframe interval check (`producer.py:127`), `StateFrame.timestamp_us` (`scene.advance`), `moq.Timestamp(state_us, MICRO)` written to `self.state`, and `self.wrist.publish(self.scene.simulation, timestamp)` (`video.py:50-84`, ensuring `Wrist` video frames—including I-frames after park/wake resets—receive strictly increasing `MICRO` timestamps aligned with `state`). Record `self._last_state_us = state_us` once the `state` track write succeeds; record `self._last_status_us = status_us` alongside `self.last_status = status` once `self.status.update(...)` succeeds (propagating closed-track errors rather than swallowing them).
   - Update `stage/mujoco/tests/test_demand.py`'s clock stub to supply `.value`/`.scale` timestamps and add deterministic tests covering:
     - Same-tick consecutive `state` frames and `wrist.publish` receiving the guarded `MICRO` timestamp (plus mixed-scale conversion and unscaled-clock rejection).
     - Zero-sleep park/wake (`watching` `True -> False -> True` at one clock tick), verifying the reopened `state` group, `StateFrame.timestamp_us`, and `wrist.publish` all strictly advance.
     - Backwards clock step (clock regression) on both `state` and `status`.
     - Consecutive `status` transitions at the same microsecond (including startup pre-announce tick + immediate loop tick) advancing `_last_status_us` independently of `_last_state_us`, plus a fresh `Publisher` generation starting with independent floors.

Prior art in this repository:
- `hang/app/src/room/metadata.ts:320-326` (`Json.next(track, Moq.Time.Timestamp.now())`)
- `fleet/worker/src/worker.rs:472-477` (`self.published_us = elapsed.max(self.published_us + 1)`)
- `stage/godot/rs/src/main.rs:264-267` (`self.last_status = elapsed.max(self.last_status + 1)`)
- `shared/ui/src/control.ts:125-130` (`this.#micros = Math.max(this.#micros + 1, ...)`)
- `carla/sim/moq_carla_sim/publish.py:194-225` ([PR #106](https://github.com/moq-dev/demos/pull/106), per-publisher `_last_tick` and integer `MICRO` rescaling)

Provenance (for the implementation PR's `quest pr caused-by`):
- [PR #71](https://github.com/moq-dev/demos/pull/71) (`f6a6dd5`, "Build MuJoCo Stage v1 producer") introduced `stage/mujoco/moq_stage_mujoco/producer.py`.
- `boy/web/src/game.ts` and `boy/rs/src/status.rs` trace to initial import `fadd272` (no culprit PR).

Non-goals:
- `world/rs/src/stream.rs:233`, `pointcloud/rs/src/stream.rs:129`, and `stage/godot/rs/src/main.rs:282` sit behind multi-millisecond render loops and stay out of scope unless trivial.
- Do not add local `@moq/*` shims or wait on upstream `moq-json`/`@moq/json` auto-bumping (`AGENTS.md`).
- Do not alter public APIs, JSON payload schemas, or Stage/Boy wire formats.

Verification:
- `bun run --cwd boy/web test`
- `cargo test -p moq-boy`
- `just check-stage`
- `just ci`
- `just boy-smoke` and `just stage-smoke`

## Closes

- [#109](https://github.com/moq-dev/demos/issues/109)
