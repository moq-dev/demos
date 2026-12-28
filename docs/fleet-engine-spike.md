# Fleet engine spike

Decision date 2026-12-27. This spike compared Godot 4 and Bevy + Rapier3D for the
 replacement fleet simulator described by the completed m1 fleet spike quest.

## Decision

Use **Godot 4 Forward+ as the fleet renderer and scene/asset runtime**, with a
small Rust bridge that exports Vulkan images and timeline semaphores to the
published `moq-video` Vulkan Video backend. Keep the simulation and teleoperation
protocol in Rust where that reduces coupling. Bevy + Rapier remains a useful
headless physics or batch-simulation component, but it did not meet the 16-agent,
multi-camera rendering target in this spike.

This is a renderer decision, not a decision to copy private MoQ code into the
demo. The bridge must use the public `moq-video` external Vulkan contract or an
upstream API addition.

## Host and software

Measurements ran on `desktop`, an Intel Core Ultra 7 270K Plus with 24 logical
CPUs and 61 GiB RAM. The discrete GPU is an **AMD Radeon RX 9070**, PCI `04:00.0`,
render node `/dev/dri/renderD129`, Mesa 26.3.3, RADV GFX1201, Vulkan 1.4.363.
The machine also has an Intel integrated GPU on `/dev/dri/renderD128`.

VA-API is Mesa `radeonsi` 1.24 and advertises H.264, HEVC, and AV1 encode. There
is no NVIDIA GPU, CUDA, NVENC, or NVDEC on this host. NVIDIA results are therefore
not claimed here. The local `nixos` host does have an RTX 3070 Ti, driver
580.196.07, and NVENC, but it was used only to verify the target inventory, not
for these measurements.

Versions were Godot 4.7.2, Bevy 0.20.1, `bevy_rapier3d` 0.37.0, Rapier3D 0.36.1,
and published `moq-video` 0.22.11. Godot used a Weston headless Vulkan compositor
so the engine selected `AMD Radeon RX 9070 (RADV GFX1201)`. Bevy used wgpu Vulkan
through the same compositor. The scene is a generated glTF yard using CC0 Poly
Haven asphalt, brick, concrete, corrugated iron, and rusty-metal textures.

## Rendering benchmark

Each active agent has an SD 426x240 and HD 1280x720 camera. Idle agents have both
cameras disabled. The scene contains 16 moving bodies, PBR materials, shadows,
and 23,352 visible environment primitives. CPU is process CPU percentage, GPU is
the Radeon `gpu_busy_percent` average during the measured window, and VRAM is the
maximum `mem_info_vram_used` sample.

| Engine | active agents | cameras | fps | p50 ms | p95 ms | p99 ms | CPU | GPU | VRAM |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Godot Forward+ | 0 | 0 | 59.92 | 16.675 | 19.629 | 26.233 | 6.0% | 5.1% | 221 MiB |
| Godot Forward+ | 1 | 2 | 60.13 | 16.664 | 16.991 | 18.646 | 9.9% | 7.0% | 382 MiB |
| Godot Forward+ | 4 | 8 | 60.12 | 16.673 | 18.696 | 21.569 | 12.6% | 15.1% | 639 MiB |
| Godot Forward+ | 16 | 32 | 60.02 | 16.669 | 17.191 | 18.265 | 25.6% | 43.4% | 960 MiB |
| Bevy + Rapier3D | 0 | 0 | 58.78 | 16.795 | 21.676 | 30.072 | 21.0% | 5.3% | 273 MiB |
| Bevy + Rapier3D | 1 | 2 | 59.11 | 16.775 | 20.004 | 22.712 | 46.6% | 11.6% | 639 MiB |
| Bevy + Rapier3D | 4 | 8 | 54.69 | 17.096 | 25.142 | 47.074 | 94.9% | 25.0% | 1,018 MiB |
| Bevy + Rapier3D | 16 | 32 | 13.59 | 68.309 | 113.383 | 153.693 | 87.5% | 26.8% | 2,562 MiB |

The 16-agent Bevy run missed the 33.3 ms budget on all 359 measured frames. A
separate run reached 25.56 fps, so there is run-to-run variance from the shared
desktop, but every 16-camera run was below the 30 fps requirement. Godot held the
60 Hz compositor cadence with one frame over 33.3 ms in the 16-agent run.

Godot scene import took 208--244 ms in the two runs recorded. Its `load ms` value
is asset import and scene creation, not a network or encoder measurement.

## Physics-only scaling

The Bevy + Rapier ECS prototype ran 1,200 fixed updates without rendering. This
shows the strength of the Rust physics path and is deliberately separate from
the camera comparison.

| agents | average tick | p95 | p99 | simulated Hz |
| ---: | ---: | ---: | ---: | ---: |
| 16 | 1.275 ms | 4.345 ms | 10.335 ms | 784.5 |
| 32 | 1.436 ms | 4.502 ms | 14.383 ms | 696.6 |
| 64 | 1.269 ms | 4.080 ms | 7.791 ms | 787.8 |
| 128 | 1.528 ms | 4.742 ms | 9.300 ms | 654.6 |

## Published `moq-video` interop

The throwaway Vulkan probe created exportable RGBA images and timeline
semaphores, published the image with `moq-video`'s public `frame::vulkan::Slot`,
wrapped it as `Surface::Vulkan`, encoded with the published `vulkan` backend, and
published packets through `encode::Publisher`. No CPU pixel readback was used.

| output | frames | p50 encode + publish | p95 | p99 | payload bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| H.264 1280x720 | 120 | 1.424 ms | 3.816 ms | 5.193 ms | 1,989,326 |
| H.264 426x240 | 120 | 0.933 ms | 2.598 ms | 6.348 ms | 342,731 |

The public contract requires the producer to export the image allocation and
timeline semaphore, transition the image to `GENERAL`, release ownership to
`VK_QUEUE_FAMILY_EXTERNAL`, and keep the producer slot alive until the returned
completion. Godot's Vulkan render target must follow that contract. The bridge
work is therefore a focused GDExtension/C ABI adapter, not a copy of `moq-video`.

For the AMD VA-API path, FFmpeg's `h264_vaapi` test encoded 300 1280x720 frames
from a VA-API hardware upload in 1.53 s, or about 196 fps. The published
`moq-video` source also contains the DMA-BUF import, GPU resize, and VA-API encode
path. A full PipeWire capture-to-MoQ latency measurement was outside this host's
available compositor capture setup and remains a follow-up acceptance test.

## Packaging and follow-up plan

Godot is available as a pinned Nix package and ran with the Mesa RADV driver under
the headless Weston compositor. Bevy and Rapier built from crates.io with the
same Nix dev shell. The first Bevy render build was about two minutes with the
workspace compiler cache warm. The spike prototypes remain under `.tmp/` and are
not part of the change.

The follow-up plan is four independently landable `m2/fleet` quests. First,
create the Godot fleet scene with PBR glTF asset loading and 30 Hz deterministic
agent state. Second, implement the Vulkan image/timeline GDExtension bridge and
the `moq-video` H.264 ladder with a PipeWire/DMABUF fallback. Third, add the
anonymous teleoperation relay and on-demand camera demand model. Fourth, add the
Nix/container smoke test, asset license manifest, and a 16-agent acceptance
benchmark on both this AMD VA-API host and the NVIDIA NVENC host.

## Reproduction notes

The throwaway prototypes used the following commands from the worktree.

```text
nix shell nixpkgs#godot nixpkgs#mesa nixpkgs#vulkan-tools --command godot4 \
  --headless --rendering-driver vulkan --path .tmp/godot --script bench.gd

CARGO_TARGET_DIR=.tmp/bevy-target cargo build --release --bin render

nix shell nixpkgs#ffmpeg nixpkgs#mesa nixpkgs#libva-utils --command ffmpeg \
  -vaapi_device /dev/dri/renderD129 -f lavfi -i testsrc2=size=1280x720:rate=30 \
  -vf format=nv12,hwupload -c:v h264_vaapi -frames:v 300 -f null -
```

The actual Vulkan camera runs used the headless Weston compositor and selected
the Radeon render node explicitly. GPU readings came from
`/sys/class/drm/card2/device/gpu_busy_percent` and
`/sys/class/drm/card2/device/mem_info_vram_used`.
