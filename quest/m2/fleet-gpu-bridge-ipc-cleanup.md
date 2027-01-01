# [M] Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown

## Goal

Eliminate the inverted `gpu-bridge` / `fleet/worker` split from [#157](https://github.com/moq-dev/demos/pull/157) and [#161](https://github.com/moq-dev/demos/pull/161)—so `gpu-bridge` owns encoder capacity and catalog configs over IPC, `fleet/worker` drops Vulkan/NVENC linking and encoder probing (as well as 30 Hz refusal polling), `fleet/status` reports real encoder caps instead of `null` (`∞`), and both the parked worker and Godot shutdown behave cleanly.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit, superseding the earlier 35h-audit ordering):
- ✅ Sequence this Fleet IPC and `gpu-bridge` cleanup **after** [retire-carla.md](/quest/m2/retire-carla.md) so CARLA's v1 FFI shim and excluded Cargo workspace are deleted first—avoiding throwaway CARLA `VERSION == 1` IPC compatibility framing and an extra protocol-only workspace split (rejected: running before `retire-carla.md` with disposable v1 compat code).
- Prior decision (2027-01-01, maintainer, `/quest-plan` 35h audit): replace `Capacity::Probe` with explicit limits plus `Event::Limits`/`Config` so `fleet/worker` drops Vulkan/NVENC linking and encoder probing, add permit-release notifications to end 30 Hz `Demand` polling, and fix parked 250 ms wakeups and Godot teardown (rejected: minimal fixes keeping `Capacity::Probe` and duplicate worker probing).

Implementation guidance:
- **Replace `Capacity::Probe` with explicit limits & report limits/configs over IPC (`shared/gpu-bridge/`):**
  - Remove `Capacity::Probe` (`GPU_BRIDGE_CAPACITY_PROBE` in `shared/gpu-bridge/include/gpu_bridge.h`, `src/capacity.rs`, `src/ffi.rs`, `fleet/build/module/register_types.cpp`) so startup never opens up to 32 simultaneous hardware encoders on a shared GPU. Use explicit `Capacity::Limited` / `Unlimited` limits driven by `FLEET_ENCODER_PAIRS`.
  - Evolve `shared/gpu-bridge/src/protocol.rs` cleanly (no CARLA v1 `VERSION == 1` compat required once `retire-carla.md` has landed) so the bridge emits `hd_max`/`sd_max` limits and H.264 catalog configurations (`Event::Limits` / `Event::Config` or enriched `Event::Hello`) to connected workers.
  - Notify waiting streams when `Permit::drop` (`shared/gpu-bridge/src/capacity.rs:94-110`) releases an encoder permit (emitting a capacity-available / status-changed IPC event) instead of forcing workers to poll.
- **Strip Vulkan/NVENC encoder probing and polling from `fleet/worker`:**
  - Now that `shared/gpu-bridge` is a root workspace member, gate its Vulkan/encoder modules behind a Cargo feature so `fleet/worker` and `fleet_probe` share the IPC protocol + `fleet_profiles` schema directly without linking Vulkan or NVENC; keep `moq-video = { default-features = false }` purely for `moq_video::encode::{Encoded, Publisher}` track framing.
  - Remove `nvidia`/`vulkan-video` features, `libvulkan.so.1` rpath, `--encoder`/`--device-uuid`/`--driver-uuid`, and startup `video::probe()` from `fleet/worker/Cargo.toml`, `fleet/worker/src/cli.rs`, `fleet/worker/src/video.rs`, `fleet/build/default.nix`, and `fleet/run/stack.py` (`vulkaninfo` UUID scraping), building camera catalogs from the bridge's reported H.264 configs instead.
  - Add `unknown_env(prefix = "MOQ_")` to `fleet/worker/src/cli.rs:12` to match `boy/rs`, `pointcloud/rs`, and `stage/godot/rs`, **and in the same change have `fleet/run/stack.py:100,234` strip `MOQ_URL` from the worker subprocess environment** (since `~/.config/moq/fleet.env` sets `MOQ_URL` for `serve.py`, and passing it through to the worker would make `unknown_env` crash production Fleet on every start). Add a unit test verifying `stack.py` strips `MOQ_URL` from the worker env.
  - Publish the bridge's real `hd_max`/`sd_max` in `fleet/worker/src/worker.rs:451-453` so the HUD shows real limits instead of `∞`.
  - Delete `Renewals` 30 Hz `Request::Demand` polling in `fleet/worker/src/worker.rs:288-296`, retrying refused cameras on bridge permit-release events instead.
- **Fix parked idle wakeups and redundant connect wake (`fleet/worker/src/worker.rs`):**
  - Suspend the 250 ms `HEARTBEAT` `sleep_until` arm (`worker.rs:76-89`) while `!worker.awake` so a parked worker wakes zero times per second.
  - Remove the unconditional `Command::Park { active: false }` wake-on-connect (`worker.rs:46-48`), since `fleet_simulator.gd:506` already emits a full 16-agent parked snapshot immediately on connect.
- **Fix Godot teardown, startup diagnostics, and systemd double-Nix eval:**
  - Call `bridge.call("close")` in `fleet/sim/fleet_simulator.gd:_exit_tree()` (`fleet_simulator.gd:351-353`) and guard `RD::get_singleton()` null-check + render-thread safety in `fleet/build/module/register_types.cpp:99-105`.
  - Add bounded wait timeouts on teardown (`shared/gpu-bridge/src/source.rs:444`, `fleet/build/module/fleet_bridge.cpp:225`) so a GPU fault cannot hang exit indefinitely; **on timeout, leak the still-in-flight Vulkan slots/memory/semaphores or abort the process—never proceed to `vkDestroyImage`, `vkFreeMemory`, or `vkDestroySemaphore` while the GPU may still reference them**.
  - Preserve `weston.log` (dumping to stderr on failure before temp-dir cleanup) in `fleet/run/stack.py:118-124`.
  - Simplify `fleet/systemd/fleet-worker.service:10` to invoke `.#fleet` directly instead of `nix develop ... --command just ... fleet worker`, and update `shared/python/systemd/install-user-service.test.sh` with Fleet's expected `ExecStart` command.
  - Prune dead fields in `fleet/sim/fleet_simulator.gd` (`MAX_AGENTS`, `telemetry_sequence`, write-only `simulation_seconds`).
- Update `shared/gpu-bridge/src/ffi/model.rs` (Miri), `fleet/worker/src/admission/model.rs`, and `fleet/worker/tests/worker.rs` to prove the updated IPC limits/notification contract and zero parked wakeups.

Verification when executing:
- Run `just ci`, `just gpu-bridge-miri`, and on a Linux GPU host run `just gpu-bridge-gpu`, `just fleet-bridge-gpu`, and `just fleet-smoke`.

Parked: parked/m2/fleet-gpu-bridge-ipc-cleanup @ 5986ffd88cab551c4d91ca0e7dc87c76af146d70 (https://github.com/moq-dev/demos/pull/180)

## Hosts

- linux - requires a Linux GPU host to verify `gpu-bridge` Vulkan IPC, `just fleet-bridge-gpu`, and `just fleet-smoke`

## Waiting

- moq-dev/demos: Resume after retire-carla.md lands and shared/gpu-bridge joins the root Cargo workspace, as decided in #181. Remove the temporary v1 negotiation, recheck shutdown and rerun the gates before review.

## Required

- [Retire CARLA, delete v1 FFI shim, and merge shared/gpu-bridge into root workspace](/quest/m2/retire-carla.md) - deletes CARLA v1 IPC compatibility and merges `shared/gpu-bridge` into the root Cargo workspace first

## Related

- [Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - touches `shared/gpu-bridge` Vulkan slots once `moq-video` `0.23` publishes
