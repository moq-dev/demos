# Fleet bridge gate

This directory records the Godot 4 Forward+ handoff into the shared GPU bridge.
The producer module in [`build/`](build/) runs on Godot's Vulkan device and calls
only the v2 C ABI in [`shared/gpu-bridge/include/gpu_bridge.h`](../shared/gpu-bridge/include/gpu_bridge.h).
The shared crate owns the Unix socket, source slot ring, published `moq-video`
encoder, and measured encoder-capacity admission. No Fleet-specific Rust bridge
or private `moq-video` implementation is copied into this repository.

## Implemented handoff

`fleet/build/module/fleet_bridge.cpp` allocates three dedicated, single-mip
RGBA8/BGRA8 UNORM images with `TRANSFER_DST | SAMPLED | STORAGE` usage and one
exported timeline semaphore per image. It exports each allocation and semaphore
as an opaque FD and registers the complete batch with `gpu_bridge_source_open`.
The producer keeps those Vulkan objects alive through source close.

For a demanded camera, the module takes a linear lease from
`gpu_bridge_source_acquire`, waits for the previous timeline value when needed,
acquires the image from `VK_QUEUE_FAMILY_EXTERNAL`, copies the SubViewport target
on Godot's graphics queue, restores the target layout, transitions the slot to
`GENERAL`, releases ownership to `VK_QUEUE_FAMILY_EXTERNAL`, and signals the
lease's `ready` value. The bridge only returns the slot after the published
encoder signals the completion value. A failed or partial submission returns the
lease or fails the source. There is no `get_image()`, staging buffer, CPU pixel
copy, or guessed Vulkan handle path.

The module refuses a target unless it has `VK_IMAGE_USAGE_TRANSFER_SRC_BIT` and
is an RGBA8/BGRA8 UNORM image. It also refuses a device without
`VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore_fd`,
`VK_KHR_timeline_semaphore`, and an enabled `timelineSemaphore` feature. The
minimal Godot patch in [`build/patches/`](build/patches/) adds those device
requirements and marks Forward+ color targets copyable from. It adds the private
renderer submission boundary beside the Vulkan driver, so the extension never
pretends that Godot's public main `RenderingDevice` is a local device.

## Reproducible build

Godot is pinned to the `4.7.2-stable` tag at commit
`ed1daf0bf001b61586d9930840f2f1394092c079` and the source archive SHA-256 is
`e954996374cbd1cb5d72e0e3781cc537408e6ce73b010b12c6c2f308a820690a`.
Mesa 26.3.3 and Vulkan 1.4.363 are the AMD RADV reference environment. The
published bridge dependencies remain pinned to `moq-video` 0.22.11 and
`moq-net` 0.22.6.

Offline preflight and the C++ ABI syntax check run on every host:

```text
just fleet-bridge-check
```

A fresh Godot checkout is patched only after its tag and commit are verified.
The script installs the module and the shared ABI header under
`modules/fleet_bridge/`:

```text
GODOT_SOURCE=/path/to/godot-4.7.2 \
GODOT_SOURCE_COMMIT=ed1daf0bf001b61586d9930840f2f1394092c079 \
GODOT_SOURCE_SHA256=e954996374cbd1cb5d72e0e3781cc537408e6ce73b010b12c6c2f308a820690a \
./fleet/build/build.sh --source /path/to/godot-4.7.2
```

`fleet/build/Containerfile` and `fleet/build/flake.nix` provide the pinned
compiler, Vulkan headers, and source-hash contract. The live engine build and
relay test require Linux with Weston and an AMD RADV or NVIDIA Vulkan encoder.

## Encoder capacity and live proof

The v2 ABI accepts `GPU_BRIDGE_CAPACITY_PROBE` (`capacity_enabled = 2`). The
first source registration measures real `moq-video` encoder sessions for 1280x720
HD and 426x240 SD, drops all throwaway sessions, and publishes one immutable
budget to `Admission`. Demand receives an exact `Status` event. HD falls back to
an opened SD rendition, while negative capacity refuses cleanly without a
crash. CARLA's frozen v1 adapter keeps its unlimited behavior.

The GPU gate is intentionally separate from `just ci`:

```text
just fleet-bridge-gpu
```

On an AMD RADV host this runs the Forward+ probe and the native module smoke
publisher. The acceptance harness starts a local `moq-relay`, sends the shared
bridge's Annex-B packets to a standalone publisher, and verifies an IDR and
subsequent decoded frames with `moq watch` or `@moq/watch`.

The spike supplied these published-backend reference measurements. They exclude
Godot render submission and therefore are not presented as a capture-to-MoQ
measurement:

| Backend | Resolution | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| AMD RADV (`vulkan`) | 1280×720 | 1.424 ms | 3.816 ms | 5.193 ms |
| AMD RADV (`vulkan`) | 426×240 | 0.933 ms | 2.598 ms | 6.348 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 1280×720 | 4.880 ms | 7.923 ms | 8.111 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 426×240 | 1.315 ms | 5.912 ms | 7.103 ms |

The linked GPU host was not available during this offline implementation pass,
so the capture-to-encode-to-MoQ p50/p95/p99 and live relay decode remain to be
recorded by `just fleet-bridge-gpu`. The module and bridge fail closed until that
run succeeds. No CPU-readback fallback is permitted.
