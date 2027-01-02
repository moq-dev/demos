# [M] Optimize Fleet gpu-bridge and worker media/IPC hot paths

## Goal

Eliminate serialization, memory-copy, idle-VRAM, and IPC-buffering bottlenecks in `shared/gpu-bridge` and `fleet/worker`—pipelining concurrent HD+SD hardware encoding, allocating SubViewports and exported Vulkan slots lazily on demand (cutting ~500 MiB idle VRAM and freeing headroom for M4 Thermal IR), replacing per-frame IPC allocations/copies with scatter-gather `writev` + persistent `BytesMut` + burst-sized buffered channels, and landing profile-verified `worker.rs` and Vulkan barrier wins—measured with `swole` and `just fleet acceptance`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` root-causes & physics-limits):
- ✅ Sequence this quest after [`/quest/m2/fleet-gpu-bridge-ipc-cleanup.md`](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) and **before** [`/quest/m5/gpu-bridge-rattle-core.md`](/quest/m5/gpu-bridge-rattle-core.md) and [`/quest/m5/fleet-worker-rattle-core.md`](/quest/m5/fleet-worker-rattle-core.md) so the settled fast protocol, lazy slot lifecycle, and static-manifest IPC are what get ported and proved in Rattle (rejected: porting unoptimized IPC/status/slot patterns into Rattle only to rewrite them).
- ✅ Require a real GPU timeline trace before modifying `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` → `VK_PIPELINE_STAGE_TRANSFER_BIT` (`fleet_bridge.cpp:194`, `godot-4.7.2-vulkan-bridge.patch:50`), and profile `worker.rs`'s `changed()` waker churn and `fleet/status` serialization before changing them—dropping unmeasured micro-tweaks (like `source.check()`'s uncontended mutex at ~tens of µs/s) and keeping only measured gains (rejected: touching Vulkan sync patches or micro-optimizing noise without a trace).

Physical budget & baseline:
- **Concurrent HD+SD encoding (`shared/gpu-bridge/src/stream.rs:674-687, 711-724`):** When both SD and HD are demanded on a camera, `Encoding::encode()` runs `sd.encode(&frame)` + blocking `sd.receive()` before submitting `hd.encode(&frame)` + `hd.receive()`, serializing both hardware encode latencies (`~4–10 ms` sum) while holding the capture slot in-flight. Target: submit `encode(&frame)` to all planned renditions before draining `receive()`, overlapping GPU/NVENC execution.
- **Idle VRAM (`fleet/sim/fleet_simulator.gd:369-388, 440-446`, `fleet/build/module/fleet_bridge.cpp:32-80`):** Startup eagerly allocates all 28 SubViewports × 3 dedicated `VK_MEMORY_DEDICATED_ALLOCATE_INFO` slots (`84` `vkAllocateMemory` allocs = `172 MB` export slots + `~350–500 MB` Forward+ HDR/depth/cluster buffers + `336` FDs) permanently even at 0 viewers. Target: lazy/on-demand SubViewport + 3-slot creation (or bounded active pool), freeing `~500 MiB` idle VRAM and unlocking M4's 14 thermal tracks.
- **Bridge & sensor IPC (`shared/gpu-bridge/src/{protocol,server}.rs`, `fleet/worker/src/{bridge,lidar,sim}.rs`):** At 28 streams × 30 fps (`840` frames/s, `~8.4 MB/s`), `Event::encode()` reallocates `BytesMut::new()` + copies every H.264 AU, `Output::try_send()` linearly scans `worker.frames` (`FRAME_DEPTH = 128`) under a global mutex, `Output::write()` calls `write_all` per frame (`840+` syscalls/s), and `bridge.rs:80` allocates zero-initialized `vec![0; length]` per frame (`8.4 MB/s` `memset(0)`). `lidar.rs:76-79` has no `BufReader` (`3` syscalls/scan = `~500`/s + `2.5 MB/s` `memset(0)`) and uses `mpsc::channel(2)` despite 6-scan single-tick bursts (`sim.rs:230` uses `channel(4)` despite 7-message bursts), causing partial-write drops. Target: `write_vectored` (`IoSlice` stack header + `&frame.payload`) batching drained frames (**0 allocs, 0 payload copies**, ~10× fewer syscalls), O(1) `(id, rendition)` depth tracking, `BufReader(64 KiB)` + persistent `BytesMut` in `bridge.rs`/`lidar.rs`, burst-sized channels (`≥16`), and dynamic queue budgets instead of hardcoded `FLEET_CAMERAS = 16 * 2`.
- **Worker hot loop (`fleet/worker/src/worker.rs:82-140, 491-544`, `sim.rs:265-279`):** Profile first: inline `changed()` re-polls 56 `track::Demand` handles on every `select!` iteration (`~67,200` waker reg/unreg/s); `Worker::publish()` builds a `serde_json::Value` DOM (~8–9k allocs/s) + Deflate at `30 Hz` even when `!status_demand.wanted()`; Godot re-sends static `id`/`kind`/`cameras`/`sensors` (`~36 KB/s`) on every 30 Hz pose.

Implementation guidance:
- **Pipelined encode & lazy slots (`shared/gpu-bridge/`, `fleet/sim/`):**
  - Submit `encode(&frame)` across all active renditions before calling `receive()` in `stream.rs`.
  - Lazily instantiate/register a camera's SubViewport and 3-slot export ring on first demand (tearing down on park or idle eviction). Add a by-name demand query to the bridge ABI (e.g. `gpu_bridge_stream_wanted(bridge, name)` / `bridge.stream_wanted(name)`) so Godot can detect first-viewer demand before `add_camera` registers a SubViewport and its exported slots, verifying no slot-lifecycle regression in `ffi/model.rs`, `just gpu-bridge-miri`, and `just fleet-bridge-gpu`.
- **Zero-copy IPC & buffered/burst-sized sockets (`shared/gpu-bridge/src/server.rs`, `fleet/worker/src/{bridge,lidar,sim}.rs`):**
  - Format `Event::Frame` headers on the stack and use `write_vectored` (`IoSlice`) batching drained frames; maintain O(1) per-`(id, rendition)` counts; derive `CONTROL_DEPTH`/`FRAME_DEPTH` from open streams rather than hardcoded `16 * 2`.
  - Wrap `lidar.rs` socket in `BufReader::with_capacity(64 * 1024, socket)`, reuse persistent `BytesMut` read buffers in `bridge.rs` and `lidar.rs`, and size `lidar.rs`/`sim.rs` channels to `>= 16`.
- **Profile-gated `worker.rs` & Vulkan barrier wins:**
  - Profile `fleet/worker` under full 28-stream + 11-LiDAR load; if `changed()` waker churn or `fleet/status` DOM/Deflate shows up measurably, switch to a persistent demand wake, serialize `OwnedSnapshot` directly without `serde_json::Value` (gating 30 Hz publishes on `status_demand.wanted()` while still publishing immediately on wake/joiner arrival), and split static agent manifests from 30 Hz numeric poses (updating `fleet/fixtures/ipc.json`).
  - Capture a real GPU timeline trace of `fleet_bridge.cpp` capture submissions; narrow `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` → `VK_PIPELINE_STAGE_TRANSFER_BIT` (`fleet_bridge.cpp:194`, `godot-4.7.2-vulkan-bridge.patch:50`) **only** if the trace shows real serialization stalls on active or `Previous::Skipped` slots.
- **Measurement & hillclimb gate:** Add `swole` benchmarks (`benches/`) for IPC framing/parsing and worker ingest/publish (`swole sim` / `swole bench`) plus before/after `just fleet acceptance --json` (capture-to-encoded p50/p95/p99, worker CPU %, VRAM MiB, dropped LiDAR scans) on AMD (and NVIDIA post-CARLA). Keep only measured gains; revert anything inside noise.

Verification when executing:
- Run `just ci`, `just fuzz-wire`, `just gpu-bridge-miri`, and on a Linux GPU host run `just gpu-bridge-gpu`, `just fleet-bridge-gpu`, `just fleet-smoke`, and before/after `just fleet acceptance`.

## Hosts

- linux - requires a Linux GPU host to profile NVENC/RADV encode pipelining, lazy VRAM slots, and run `just gpu-bridge-gpu`, `just fleet-bridge-gpu`, `just fleet-smoke`, and `just fleet acceptance`

## Required

- [Report encoder limits and configs from gpu-bridge and fix Fleet worker/Godot idle and teardown](/quest/m2/fleet-gpu-bridge-ipc-cleanup.md) - settles the post-CARLA IPC protocol and merges `shared/gpu-bridge` into the root workspace first

## Related

- [Bump shared/gpu-bridge to moq-video 0.23 and audit unsafe Vulkan slots](/quest/m2/bump-moq-video-023.md) - touches `shared/gpu-bridge/src/source.rs` Vulkan `Slot` calls
- [Add on-demand Thermal IR camera track and RGB/Thermal overlay to Fleet](/quest/m4/fleet-thermal-camera-overlay.md) - lazy SubViewport/slot allocation unlocks VRAM headroom for 14 extra thermal tracks
- [Rewrite gpu-bridge protocol, capacity, and slot-lifecycle cores in native Rattle](/quest/m5/gpu-bridge-rattle-core.md) - ports the finalized IPC protocol and slot lifecycle to Rattle
- [Rewrite Fleet worker admission, teleop, IPC, and sensor cores in native Rattle](/quest/m5/fleet-worker-rattle-core.md) - ports the finalized worker IPC/manifest/status core to Rattle
