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
on Godot's graphics queue, leaves target layout tracking to Godot, transitions the slot to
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
requirements. The module asserts that existing Forward+ color targets are
copyable from. Godot tracks the source layout through a `COPY_FROM` graph
callback. Its normal locked queue submission carries the slot timeline values.

## Reproducible build

Godot is pinned to the `4.7.2-stable` tag at commit
`ed1daf0bf001b61586d9930840f2f1394092c079` and the source archive SHA-256 is
`a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481`.
Mesa 26.3.2 and Vulkan 1.4.363 are the AMD RADV reference environment. The
published bridge dependencies remain pinned to `moq-video` 0.22.11 and
`moq-net` 0.22.6.

Offline module and patch preflight runs on every host.

```text
just fleet-bridge-check
```

From the repository root on Linux, use the locked Fleet shell for both the
build and the GPU test. The shell supplies the compiler, Wayland scanner,
Weston, ffmpeg, Mesa, and published MoQ tools. The build script verifies the
checkout tag and commit, installs the v2 header and static library, and runs
SCons. Use a fresh source directory, as the patch modifies it in place.

```bash
git clone --depth 1 --branch 4.7.2-stable https://github.com/godotengine/godot.git .tmp/godot-4.7.2
nix develop .#fleet --command cargo build --release --locked --lib --manifest-path shared/gpu-bridge/Cargo.toml
nix develop .#fleet --command ./fleet/build/build.sh --build \
  --source .tmp/godot-4.7.2 --bridge-library shared/gpu-bridge/target/release/libgpu_bridge.a
```

## Encoder capacity and live proof

The v2 ABI accepts `GPU_BRIDGE_CAPACITY_PROBE` (`capacity_mode = GPU_BRIDGE_CAPACITY_PROBE`). The
first source registration measures real `moq-video` encoder sessions for 1280x720
HD and 426x240 SD, keeping the mixed sessions alive together. The probe attempts
up to four sessions per rendition and publishes one immutable, conservative
budget to `Admission`. Demand receives an exact `Status` event. HD falls back to
an opened SD rendition, while negative capacity refuses cleanly without a
crash. CARLA's frozen v1 adapter keeps its unlimited behavior.

The GPU gate is intentionally separate from `just ci`:

```text
nix develop .#fleet --command just fleet-bridge-gpu
```

The probe defaults to the x86_64 binary under `.tmp/godot-4.7.2/bin`.
Set `GODOT_BIN` to the absolute path for other builds. The login session
needs access to the GPU render node. The compositor uses a short private
runtime path and the GL renderer, as the Pixman backend does not provide
the dma-buf support required by the Vulkan Wayland surface.

On an AMD RADV host this runs the Forward+ probe and the native module smoke
publisher. The acceptance harness starts a local `moq-relay`, sends the shared
bridge's Annex-B packets to a standalone publisher, and verifies an IDR and
subsequent decoded frames with the published `moq` import/export commands and
ffmpeg.

The spike supplied these published-backend reference measurements. They exclude
Godot render submission and therefore are not presented as a capture-to-MoQ
measurement:

| Backend | Resolution | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| AMD RADV (`vulkan`) | 1280×720 | 1.424 ms | 3.816 ms | 5.193 ms |
| AMD RADV (`vulkan`) | 426×240 | 0.933 ms | 2.598 ms | 6.348 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 1280×720 | 4.880 ms | 7.923 ms | 8.111 ms |
| NVIDIA RTX 3070 Ti (`nvenc`) | 426×240 | 1.315 ms | 5.912 ms | 7.103 ms |

The live gate was run on `desktop` with an AMD Radeon RX 9070, Mesa 26.3.2,
and Vulkan 1.4.363. Startup reached the probe ceiling of four HD and four SD sessions. The hardware may support more.
The patched Godot Forward+ scene produced 120 frames at each resolution. The
Rust harness sent each Annex-B stream through the published `moq import` and
`moq export` commands over a local `moq-relay`, then decoded the resulting H.264
with ffmpeg. Both red and blue SubViewport transitions were present in both
decoded tracks. The producer records Linux monotonic time before acquiring a lease. The two
endpoints are the worker reading a complete bridge packet and the subscriber
reading that same access unit byte for byte. Annex-B import buffers until the
next start code, roughly one frame at 30 Hz. The latency excludes ffmpeg decode.

| Resolution | Capture to encoded packet p50 / p95 / p99 | Capture to MoQ subscriber p50 / p95 / p99 |
| --- | --- | --- |
| 426×240 | 2.297 / 3.213 / 3.454 ms | 36.361 / 38.075 / 38.513 ms |
| 1280×720 | 4.734 / 5.797 / 6.123 ms | 38.725 / 40.828 / 41.247 ms |

On NVIDIA, `gpu.sh` selects NVENC and requires the NVIDIA kernel driver,
CUDA and NVENC libraries. The earlier RTX 3070 Ti probe (driver 580.196.07)
ran out of memory after five concurrent HD sessions under CARLA load.
The live Godot and relay measurements above cover AMD only.
