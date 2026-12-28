# Fleet bridge gate

This directory records the first fleet implementation gate. The Rust crate in
`bridge/` contains the socket protocol, demand wake/park state, bounded slot
ring, and deterministic encoder-capacity admission. It consumes only published
`moq-video` 0.22.11 and `moq-net` 0.22.6.

## Stop condition and evidence

The Godot handoff is intentionally stopped. Godot 4.7.2's
`RenderingDevice.get_driver_resource` can expose raw Vulkan handles, including a
queue and texture image. The checked-in probe observed
`rendering_device=<RenderingDevice#...>`, a non-zero `vk_image`, a non-zero
`vk_queue`, and `usage_bits=139` on the RX 9070. Those bits include Godot's
sampling, storage, and copy-from flags for this run, but the public SubViewport
API does not promise that usage for every render target. More importantly,
GDExtension has no supported hook that establishes the renderer's submission
completion and inserts the required whole-image barrier before a
`VK_QUEUE_FAMILY_EXTERNAL` release. The main RenderingDevice returned by
`RenderingServer.get_rendering_device()` is not a local RenderingDevice, while
Godot documents `submit()` and `sync()` as local-device-only operations. The
published `moq-video` contract also requires an acquire after its returned
completion. Guessing handles would race Godot or use an image with incompatible
usage. Calling `get_image()` would violate the zero-copy requirement, so the
adapter refuses to start instead of introducing a CPU fallback. An upstream
Godot API patch that declares the SubViewport transfer usage and synchronization
boundary is required before this gate can be promoted.

Run `fleet/bridge/godot-probe.sh` with pinned `godot` and `weston` binaries to
repeat the probe on a Vulkan host. The observed Forward+ run printed
`Godot Engine v4.7.2.stable.nixpkgs.ed1daf0bf`,
`AMD Radeon RX 9070 (RADV GFX1201)`, `texture_rid=RID(...)`,
`rendering_device=<RenderingDevice#...>`, non-zero image and queue handles, and
`usage_bits=139`. The probe also records
`external_semaphore_api=false`, because the pinned `RenderingDevice` method
surface has no semaphore import/export or queue-submit method, and records
`main_rendering_device_submit_sync=unsupported_local_device_only`, matching the
pinned `RenderingDevice.xml` contract that `submit()` and `sync()` are only
available for local devices. A headless-only run printed
`rendering_device=<Object#null>`.
The checked-in Rust adapter returns the exact blocker and has a test asserting
that hot-path readback remains forbidden. There is no fake Vulkan handoff and no
private `moq-video` fork.

## Host and versions

The target host is `desktop` with AMD Radeon RX 9070, RADV GFX1201, Mesa
26.3.3, Vulkan 1.4.363, and Godot 4.7.2 from the spike environment. The
published crate is pinned to `moq-video` 0.22.11 with its `vulkan-video` and
`nvidia` features. The NVIDIA notes from the spike remain applicable to the
future adapter path. RTX 3070 Ti driver 580.196.07 used Vulkan 1.4.312 and
showed NVENC OOM after five concurrent 1280x720 sessions under the shared
CARLA load. The admission planner therefore downgrades to an opened SD
rendition or refuses cleanly and emits a status event. It does not claim
implicit sharing.

No capture-to-encode-to-MoQ latency is claimed for this gate. The existing
throwaway probe measured the published backend only, without Godot capture.
AMD RADV at 1280x720 was p50 1.424 ms, p95 3.816 ms, p99 5.193 ms. At
426x240 it was p50 0.933 ms, p95 2.598 ms, p99 6.348 ms. The NVIDIA probe was
p50 4.880 ms, p95 7.923 ms, p99 8.111 ms at 1280x720 and p50 1.315 ms, p95
5.912 ms, p99 7.103 ms at 426x240. These are backend probe measurements and
exclude the unavailable Godot synchronization leg.

## Offline and live checks

`just fleet-bridge-check` runs formatting, clippy, and unit tests for the
standalone crate. `just fleet-bridge-gpu` runs the checked-in ignored Forward+
probe on Linux with Weston and a Vulkan GPU. It verifies the live texture and
queue handles, usage bits, and the headless `RenderingDevice` result. It does
not claim a handoff because the main device has no supported external barrier
or semaphore boundary. `fleet/bridge/examples/smoke.rs` round-trips the socket
vectors. A live decode acceptance command remains blocked until an upstream
Godot synchronization API patch lands. At that point it will start a local
`moq-relay`, feed the bridge's Annex-B frames into the worker, and inspect the
track with `moq watch` or `@moq/watch`.
