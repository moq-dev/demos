# Fleet bridge gate

This directory records the first fleet implementation gate. The Rust crate in
`bridge/` contains the socket protocol, demand wake/park state, bounded slot
ring, and deterministic encoder-capacity admission. It consumes only published
`moq-video` 0.22.11 and `moq-net` 0.22.6.

## Stop condition and evidence

The Godot handoff is intentionally stopped. Godot 4.7.2's `RenderingDevice.get_driver_resource` can expose raw Vulkan handles, including a queue and texture image. The public `SubViewport` API has no setting that guarantees the color target includes `VK_IMAGE_USAGE_TRANSFER_SRC_BIT`, and GDExtension has no supported hook that establishes renderer submission completion and inserts the required whole-image barrier before a `VK_QUEUE_FAMILY_EXTERNAL` release. The published `moq-video` contract also requires an acquire after its returned completion. Guessing handles would race Godot or use an image with incompatible usage. Calling `get_image()` would violate the zero-copy requirement, so the adapter refuses to start instead of introducing a CPU fallback. An upstream Godot API patch that declares the SubViewport transfer usage and synchronization boundary is required before this gate can be promoted.

The checked-in probe is `fleet/bridge/src/godot.rs`. It returns the exact
blocker and has a test asserting that hot-path readback remains forbidden.
There is no fake Vulkan handoff and no private `moq-video` fork.

## Host and versions

The target host is `desktop` with AMD Radeon RX 9070, RADV GFX1201, Mesa
26.3.3, Vulkan 1.4.363, and Godot 4.7.2 from the spike environment. The
published crate is pinned to `moq-video` 0.22.11 with its `vulkan-video` and
`nvidia` features. The NVIDIA notes from the spike remain applicable to the
future adapter path. RTX 3070 Ti driver 580.196.07 used Vulkan 1.4.312 and
showed NVENC OOM after five concurrent 1280x720 sessions under the shared
CARLA load. The admission planner therefore downgrades to SD, shares an
existing rendition, or refuses cleanly and emits a status event.

No capture-to-encode-to-MoQ latency is claimed for this gate. The existing
throwaway probe measured the published backend only, without Godot capture.
AMD RADV at 1280x720 was p50 1.424 ms, p95 3.816 ms, p99 5.193 ms. At
426x240 it was p50 0.933 ms, p95 2.598 ms, p99 6.348 ms. The NVIDIA probe was
p50 4.880 ms, p95 7.923 ms, p99 8.111 ms at 1280x720 and p50 1.315 ms, p95
5.912 ms, p99 7.103 ms at 426x240. These are backend probe measurements and
exclude the unavailable Godot synchronization leg.

## Offline and live checks

`just fleet-bridge-check` runs formatting, clippy, and unit tests for the
standalone crate. `just fleet-bridge-gpu` is reserved for the future Godot/Vulkan
smoke test and runs ignored tests only. `fleet/bridge/examples/smoke.rs`
round-trips the socket vectors. A live decode acceptance command will start a
local `moq-relay`, feed the bridge's Annex-B frames into the worker, and inspect
the track with `moq watch` or `@moq/watch` after the Godot handle patch lands.
