# Fleet bridge gate

This directory records the first fleet implementation gate following the
[fleet engine spike](../docs/fleet-engine-spike.md). The standalone Rust crate
in [`shared/gpu-bridge/`](../shared/gpu-bridge/) (`gpu-bridge`) implements the socket protocol,
demand wake/park state, bounded slot ring, and deterministic encoder-capacity
admission. It consumes only published `moq-video` 0.22.11 and `moq-net` 0.22.6.

## Stop condition and evidence

The Godot handoff is intentionally stopped. Godot 4.7.2's
`RenderingDevice.get_driver_resource` exposes raw Vulkan handles, including a
queue and texture image, but is insufficient for zero-copy `moq-video` interop:

- The public `SubViewport` API does not guarantee transfer-source usage for
  every render target.
- GDExtension has no supported hook that establishes renderer submission
  completion, imports/exports external semaphores, or inserts the required
  whole-image barrier before a `VK_QUEUE_FAMILY_EXTERNAL` release and acquire
  after `moq-video`'s returned completion.
- `RenderingServer.get_rendering_device()` returns the main `RenderingDevice`,
  while Godot's `RenderingDevice.xml` contract restricts `submit()` and `sync()`
  to local devices only.

Guessing handles would race Godot or use an image with incompatible usage, and
calling `get_image()` would violate the zero-copy requirement. The Godot engine
module and patch must guarantee `SubViewport` transfer usage and expose the
synchronization boundary.

Run [the Godot probe](../shared/gpu-bridge/godot-probe.sh) with pinned `godot` and
`weston` binaries to repeat the probe on a Vulkan host:

- **Forward+ run:** `Godot Engine v4.7.2.stable.nixpkgs.ed1daf0bf`,
  `AMD Radeon RX 9070 (RADV GFX1201)`, `texture_rid=RID(...)`,
  `rendering_device=<RenderingDevice#...>`, non-zero `vk_image` and `vk_queue`,
  `usage_bits=139` (sampling, storage, and copy-from on this run),
  `external_semaphore_api=false`, and
  `main_rendering_device_submit_sync=unsupported_local_device_only`.
- **Headless-only run:** `rendering_device=<Object#null>`.

## Host, versions, and backend probe baselines

The target host is `desktop` with AMD Radeon RX 9070, RADV GFX1201, Mesa
26.3.3, Vulkan 1.4.363, and Godot 4.7.2 from the spike environment.
`gpu-bridge` uses `moq-video` 0.22.11 with its `nvidia` and
`vulkan-video` features. On the NVIDIA host (RTX 3070 Ti, driver 580.196.07,
Vulkan 1.4.312), NVENC hit OOM after five concurrent 1280×720 sessions under
shared CARLA load, so the admission planner downgrades to an opened SD
rendition or refuses cleanly with a status event rather than claiming implicit
sharing.

No capture-to-encode-to-MoQ latency is claimed for this gate. The spike's
throwaway probe measured only the published encoder backends (excluding Godot
capture/synchronization):

| Backend | Resolution | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| AMD RADV (`vulkan`) | 1280×720 | 1.424 ms | 3.816 ms | 5.193 ms |
| AMD RADV (`vulkan`) | 426×240 | 0.933 ms | 2.598 ms | 6.348 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 1280×720 | 4.880 ms | 7.923 ms | 8.111 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 426×240 | 1.315 ms | 5.912 ms | 7.103 ms |

## Using the shared bridge

Pass `Hardware::AmdRadv` or `Hardware::NvidiaNvenc` to `Bridge::start` via
`Options`. Both features are enabled by default. A startup probe can hold the
sessions returned by `Hardware::probe` together, then drop them and supply
`Some(EncoderCapacity { hd, sd })`. Only an explicit budget limits demand.
The bridge answers each limited demand with a `Status` event (0x85) giving
the actual HD and SD selections. HD can fall back only to an opened SD track.

Fleet advertises both tracks before subscribing to camera frames. During
deployment, run `Hardware::config` followed by `moq_video::encode::Config::probe`
once per distinct rendition on the target device. Supply the resulting in-band
H.264 catalog entries to the worker as startup data. Regenerate them when the
device, driver, backend or encoding settings change. This probe reads RADV's
session headers without submitting a CPU picture. The worker can advertise
even a temporarily refused track and verify the real SPS against its catalog.

For Vulkan or limited sessions, send `Demand` after `Open` without waiting
for `Config`. The bridge extracts each track's Annex-B SPS/PPS from its
first real keyframe and queues the config before that frame. CARLA v1 uses
unlimited NVENC, gets configs at open, and never receives status events.
A draining encoder still counts against capacity after a park or reconnect.
Keep the subscriber's requested mask separate from the granted mask in
`Status`. Until they match, renew outstanding requests on simulation pose
updates, one camera per tick in round-robin order. Wait for that camera's
previous reply before renewing it. Stop when admitted or unsubscribed,
and send zero demand immediately on park. This lets an unchanged subscription
recover from a refusal or SD downgrade when the previous encoder closes.

The RX 9070 stand-in passed with Mesa 26.3.1 and Vulkan 1.4.363. Mesa
26.0.8 on the same host lacked encode queue status queries. When multiple
drivers are installed, select a compatible RADV ICD with `VK_DRIVER_FILES`
and use its matching Vulkan loader. On a mixed GPU host, set
`GPU_BRIDGE_BACKEND=vulkan` to test AMD or `nvenc` to test NVIDIA.

## Checks

- `just gpu-bridge-check` (Linux) — formatting, clippy, and unit tests for the shared bridge.
- `just gpu-bridge-gpu` runs a Vulkan stand-in through socket delivery, H.264 decode, and color checks on NVIDIA or AMD RADV.
- `just fleet-bridge-gpu` (Linux + Weston + Vulkan GPU) — runs the ignored Forward+ probe and checks that it reports a `RenderingDevice`, texture/queue handles, usage bits, and the missing synchronization APIs.
- [`smoke.rs`](../shared/gpu-bridge/examples/smoke.rs) — round-trips the Unix socket protocol vectors.

A live decode acceptance check (local `moq-relay` + bridge Annex-B frames inspected with `moq watch` or `@moq/watch`) remains blocked until the Godot synchronization boundary lands.
