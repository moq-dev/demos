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
requirements. It adds the private
renderer submission boundary beside the Vulkan driver, so the extension never
pretends that Godot's public main `RenderingDevice` is a local device.

## Reproducible build

Godot is pinned to the `4.7.2-stable` tag at commit
`ed1daf0bf001b61586d9930840f2f1394092c079` and the source archive SHA-256 is
`a18ce0ccec3ecc40b0dd6c4f5132ca934e9fb7c2979717940ff32aee1eb35481`.
Mesa 26.3.2 and Vulkan 1.4.363 are the AMD RADV reference environment. The root `.#fleet` shell supplies the matching Mesa ICD and published MoQ tools. The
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
nix develop .#fleet --command ./fleet/build/build.sh \
  --source /path/to/godot-4.7.2 \
  --bridge-library /path/to/shared/gpu-bridge/target/release/libgpu_bridge.a \
  --build
```

Build the bridge archive first with `nix develop .#fleet --command cargo build
--release --manifest-path shared/gpu-bridge/Cargo.toml`. The script rejects any
source commit or archive hash other than the pinned Godot 4.7.2 values above.

`fleet/build/Containerfile` and the root `.#fleet` shell provide the pinned
compiler, Vulkan headers, and source-hash contract. The live engine build and
relay test require Linux with Weston and an AMD RADV or NVIDIA Vulkan encoder.

## Encoder capacity and live proof

The v2 ABI accepts `GPU_BRIDGE_CAPACITY_PROBE` (`capacity_mode = GPU_BRIDGE_CAPACITY_PROBE`). The
first source registration measures real `moq-video` encoder sessions for 1280x720
HD and 426x240 SD, drops all throwaway sessions, and publishes one immutable
budget to `Admission`. Demand receives an exact `Status` event. HD falls back to
an opened SD rendition, while negative capacity refuses cleanly without a
crash. CARLA's frozen v1 adapter keeps its unlimited behavior.

The GPU gate is intentionally separate from `just ci`:

```text
nix develop .#fleet --command env \
  GODOT_BIN=/path/to/godot.linuxbsd.template_release.x86_64.llvm \
  just fleet-bridge-gpu
```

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
and Vulkan 1.4.363. Startup probing reached its cap of four HD and four SD sessions.
The patched Godot Forward+ scene produced 120 frames at each resolution. The
Rust harness sent each Annex-B stream through the published `moq import` and
`moq export` commands over a local `moq-relay`, then decoded the resulting H.264
with ffmpeg. Both red and blue SubViewport transitions were present in both
decoded tracks. The measurements below include the Godot capture timestamp.

| Resolution | Capture to encoded packet p50 / p95 / p99 | Capture to MoQ subscriber p50 / p95 / p99 |
| --- | --- | --- |
| 426×240 | 2.297 / 3.213 / 3.454 ms | 36.361 / 38.075 / 38.513 ms |
| 1280×720 | 4.734 / 5.797 / 6.123 ms | 38.725 / 40.828 / 41.247 ms |

`fleet/build/build.sh --build` runs the pinned Godot SCons configuration with
the module, Vulkan, and Wayland enabled. The module relies on the existing
Godot render-target `CAN_COPY_FROM` usage, and refuses registration when that
usage is absent. No CPU-readback fallback is permitted.

## Relay worker

[`worker/`](worker/) publishes the fleet over MoQ and drives it. It connects to two
local sockets, and exits when either closes so a supervisor restarts it:

- `--sim-socket` (`FLEET_SIM_SOCKET`, default `$XDG_RUNTIME_DIR/fleet-sim/sim.sock`): the
  simulator's newline-delimited JSON poses and commands. The first pose fixes the agents.
- `--bridge-socket` (`FLEET_BRIDGE_SOCKET`, default `$XDG_RUNTIME_DIR/fleet-sim/bridge.sock`):
  the GPU bridge's demand and H.264. The simulator registers each camera as stream
  `{agentId}/{camera}`, for every agent and every `--cameras` name (default `front`).

```text
cargo run --release -p moq-fleet-worker -- --connect https://relay.example \
  --encoder vulkan --device-uuid <deviceUUID> --driver-uuid <driverUUID>
```

Both UUIDs come from `vulkaninfo` for the GPU the simulator renders on. At startup the
worker opens one encoder per rendition there to learn the exact catalog entries, because
the bridge encodes nothing until a viewer picks a track. A camera whose first IDR does
not match its entry is reported as `unavailable` rather than published.

The worker numbers the commands it sends the simulator itself, and `fleet/status`
translates the simulator's echo back to the driver's own `cmd_seq` and `cmd_sent_ms`.
`capacity.hd_max` and `capacity.sd_max` are `null` because the bridge reports what it
granted, not its limits.

`cargo test -p moq-fleet-worker` runs the worker against mock sockets, without a GPU.

### Conformance

[`fixtures/`](fixtures/) pins each JSON boundary with golden and hostile messages. Each side
tests only what it really encodes or decodes:

| Fixture | Encoded by | Decoded by |
| --- | --- | --- |
| [`ipc.json`](fixtures/ipc.json) `poses` | simulator | worker |
| [`ipc.json`](fixtures/ipc.json) `commands` | worker | simulator |
| [`control.json`](fixtures/control.json) | viewer | worker, which turns each input into the listed commands |
| [`status.json`](fixtures/status.json) | worker | viewer |

Lines are strings so they pin exact bytes and can hold invalid JSON. Property tests around
them run in `just ci` with fixed seeds. `just fuzz-wire` searches further.
