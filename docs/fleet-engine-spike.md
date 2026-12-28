# Fleet engine spike

Decision date 2026-12-27. This spike compared Godot 4 and Bevy + Rapier3D for the
replacement fleet simulator described by the completed m1 fleet spike quest.

## Decision

Use **Godot 4 Forward+ as the fleet renderer and scene and asset runtime**, with a
small Rust bridge as the first implementation target. Keep simulation and
teleoperation protocol code in Rust where that reduces coupling. Bevy + Rapier
remains useful for headless physics or batch simulation, but it did not meet the
16-agent, multi-camera rendering target in this spike.

This is a renderer decision, not a decision to copy private MoQ code into the
demo. The bridge must use the public `moq-video` external Vulkan contract or an
upstream API addition. This spike did not pass a Godot `SubViewport` image into
`moq-video`, so the bridge is an explicit gate on the first implementation quest.
The bridge must copy a Godot render target into a dedicated exportable slot and
prove the returned completion before this engine decision can ship. If Godot
cannot expose the required synchronization, the bridge quest must stop and bring
the evidence back before the renderer is promoted.

## Host and software

Measurements ran on `desktop`, an Intel Core Ultra 7 270K Plus with 24 logical
CPUs and 61 GiB RAM. The discrete GPU is an **AMD Radeon RX 9070**, PCI `04:00.0`,
render node `/dev/dri/renderD129`, Mesa 26.3.3, RADV GFX1201, Vulkan 1.4.363.
The machine also has an Intel integrated GPU on `/dev/dri/renderD128`.

VA-API is Mesa `radeonsi` 1.24 and advertises H.264, HEVC, and AV1 encode. There
is no NVIDIA GPU, CUDA, NVENC, or NVDEC on this host. The local `nixos` host has an
RTX 3070 Ti with driver 580.196.07 and NVENC. The fleet renderer and Vulkan probe
also ran there. That host had a CARLA process using about 5,520 MiB of VRAM during
the run, so its VRAM totals are reported with that shared-load caveat.

Versions were Godot 4.7.2, Bevy 0.20.1, `bevy_rapier3d` 0.37.0, Rapier3D 0.36.1,
and published `moq-video` 0.22.11. Godot used a Weston headless Vulkan compositor
with vsync disabled and a 60 fps cap, so the engine selected `AMD Radeon RX 9070
(RADV GFX1201)`. Bevy was windowless wgpu Vulkan with a 60 Hz schedule runner,
not compositor-paced. The scene is a generated glTF yard using CC0 Poly Haven
asphalt, brick, concrete, corrugated iron, and rusty-metal textures.

## Rendering benchmark

Each active agent has an SD 426x240 and HD 1280x720 camera. Idle agents have both
cameras disabled. The generated yard has 11,676 visible environment primitives
per view. The one-agent row reports 23,352 primitives across two views and the
16-agent row reports 373,464 across 32 views. The 16 moving bodies are box
stand-ins with PBR materials and shadows, so this is a renderer-load probe rather
than evidence that final vehicle assets already match CARLA. CPU is process CPU
percentage, GPU is the Radeon `gpu_busy_percent` average during the measured
window, and VRAM is the maximum `mem_info_vram_used` sample.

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

The same Godot scene also ran on the NVIDIA host through Vulkan 1.4.312. It was
capped at 60 fps with the same 0, 1, 4, and 16 active-agent cases. CPU is the
Godot process percentage. GPU is the sampled NVIDIA utilization, which includes
the resident CARLA process and therefore does not isolate Godot or show headroom.
VRAM is total GPU usage, including that same CARLA process.

| Engine | active agents | cameras | fps | p50 ms | p95 ms | p99 ms | CPU | GPU | VRAM |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Godot Forward+ on RTX 3070 Ti | 0 | 0 | 60.00 | 16.667 | 16.782 | 16.850 | 20.8% | 89.2% | 5,792 MiB |
| Godot Forward+ on RTX 3070 Ti | 1 | 2 | 60.00 | 16.665 | 16.792 | 16.857 | 27.9% | 89.1% | 5,933 MiB |
| Godot Forward+ on RTX 3070 Ti | 4 | 8 | 60.00 | 16.666 | 16.765 | 16.847 | 27.9% | 92.7% | 6,220 MiB |
| Godot Forward+ on RTX 3070 Ti | 16 | 32 | 60.00 | 16.666 | 16.807 | 16.866 | 41.1% | 99.0% | 6,540 MiB |

Bevy was not run on the RTX 3070 Ti. Its 16-agent comparison rows are AMD
RADV measurements only. The NVIDIA table verifies that the Godot scene carried
its frame rate to the available NVENC host, but it is not a cross-engine NVIDIA
comparison. The renderer recommendation is therefore based on the like-for-like
AMD rows, with the NVIDIA Godot run as a portability check.

The retained 16-agent Bevy runs reached 13.59 fps with 359 of 360 frames over
33.3 ms, 17.34 fps with 332 of 360 over the budget, and 18.87 fps with 357 of 360
over the budget. An earlier run reached 25.56 fps. The shared desktop caused
substantial CPU-side variance, the GPU stayed below 37% busy, and the bottleneck
was not diagnosed. Every observed 16-agent, 32-camera run stayed below the 30 fps
requirement. Godot held its 60 fps cap with one frame over 33.3 ms in the
16-agent run.

Godot scene import took 187.9 ms with no agents, 207.6 ms with one agent, 243.8
ms with four agents, and 420.5 ms with 16 agents. Its `load ms` value is asset
import and scene creation, not a network or encoder measurement.

Both prototypes used 16 mixed box agents with dynamic bodies and deterministic
scripted circular patrol. Godot used `RigidBody3D` bodies, a static floor,
gravity for cars and ground robots, and zero gravity for the drone stand-ins.
Bevy used Rapier3D dynamic bodies, colliders, gravity scales, and a fixed 60 Hz
schedule. Neither prototype implemented autonomous navigation or a nav mesh,
and neither used final vehicle, robot, or drone dynamics. This is a renderer and
basic body-stepping comparison, not a complete autonomy benchmark. Autonomous
navigation and final agent dynamics remain acceptance work in issue #21.

## Published `moq-video` interop

The throwaway Vulkan probe created exportable RGBA images and timeline
semaphores, published the image with `moq-video`'s public `frame::vulkan::Slot`,
wrapped it as `Surface::Vulkan`, encoded with the published `vulkan` backend, and
published packets through `encode::Publisher`. No CPU pixel readback was used.
This is a single-stream interop smoke test with flat-color images and no fleet
renderer running. It does not establish that 32 encoders can run beside the
16-agent scene within a 33.3 ms frame budget.

| output | frames | p50 encode + publish | p95 | p99 | payload bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| H.264 1280x720 on RADV | 120 | 1.424 ms | 3.816 ms | 5.193 ms | 1,989,326 |
| H.264 426x240 on RADV | 120 | 0.933 ms | 2.598 ms | 6.348 ms | 342,731 |

The public contract requires a dedicated single-mip UNORM image with
`TRANSFER_DST | SAMPLED | STORAGE` usage, an exported allocation and timeline
semaphore, a transition to `GENERAL`, a release to `VK_QUEUE_FAMILY_EXTERNAL`, an
acquire back before reuse, and a live producer slot until the returned
completion. The first bridge quest must copy each Godot render target into such
a slot. Directly exporting a color attachment is not assumed to satisfy the
contract. The bridge work is a focused GDExtension and C ABI adapter, not a copy
of `moq-video`, and its Godot handoff remains unproven here.

The direct Rust route is simpler in principle because Bevy systems can call
published `moq-video` APIs in one process. The published
`render::export::Exporter` copies a wgpu texture into an exportable image and
timeline-semaphore slot and returns `Surface::Vulkan`, while
`render::request_device` enables the required external semaphore extension.
Bevy's `RenderCreation::Manual` can supply an existing wgpu device, but this
prototype did not wire the exporter or prove that handoff. Godot's route needs a
GDExtension and C ABI boundary, but it keeps the renderer and asset runtime that
met the camera target. If the Godot handoff fails, try the published Bevy
exporter path before accepting a replacement architecture.

The `vulkan` backend measured above is RADV-specific in `moq-video` 0.22.11 and
requires its non-default `vulkan-video` Cargo feature. The
NVIDIA host must select the published `nvenc` backend with the same Vulkan
external-image input. On the RTX 3070 Ti inventory host, the same probe reached
4.880 ms p50, 7.923 ms p95, and 8.111 ms p99 at 1280x720, and 1.315 ms p50,
5.912 ms p95, and 7.103 ms p99 at 426x240. These are probe results only and do
not include Godot rendering or 32 concurrent streams.

One 16-process NVENC smoke test on that shared host opened five 1280x720 sessions
and the other attempts failed with CUDA or NVENC `OutOfMemory`. This is a
memory-constrained observation, not a driver session-limit measurement. The
bridge must probe the available encoder budget at startup and fall back to a
shared camera, a lower rendition, or spectator mode when demand exceeds it.

For the AMD VA-API path, FFmpeg's `h264_vaapi` test encoded 300 1280x720 frames
from a CPU-generated frame uploaded to VA-API in 1.53 s, or about 196 fps. This
does not call `moq-video` and does not prove the Vulkan-to-DMA-BUF bridge. The
published `moq-video` source contains the DMA-BUF import, GPU resize, and VA-API
encode path, but its public API still needs a DMA-BUF constructor before a Godot
export can feed that path. The first bridge work package must either land that
upstream API or use PipeWire and CPU-upload fallback. A full PipeWire
capture-to-MoQ latency measurement was outside this host's available compositor
capture setup and remains a follow-up acceptance test.

## Packaging and follow-up plan

Godot, Weston, Mesa, and Vulkan tools came from the host's pinned Nix profile for
this run. The repository flake does not yet pin those benchmark tools, so the
prototype command below is an environment recipe rather than a reproducible
lockfile. Bevy and Rapier built from crates.io with the repository Nix dev shell.
The first Bevy render build was about two minutes with the workspace compiler
cache warm. A clean toolchain build was not measured. The spike prototypes remain
under `.tmp/` and are not part of the change.

The follow-up plan is four ordered implementation work packages tracked by
[issue #21](https://github.com/moq-dev/demos/issues/21). First,
prove the Godot-to-Vulkan-slot handoff, reuse the existing CARLA bridge, select
the `moq-video` backend, and add a PipeWire and DMA-BUF fallback. Second, create
the Godot fleet scene with PBR glTF asset loading and 30 Hz deterministic agent
state. Third, add the anonymous teleoperation relay, fleet map and grid, and
on-demand camera demand model. Fourth, add the Nix and container smoke test,
asset license manifest, and a 16-agent acceptance benchmark on both this AMD
VA-API host and the NVIDIA NVENC host. The bridge and acceptance quests are
work gates before a user-facing fleet launch.

The Quest guide requires implementation PRs to add no quests except moves and
rollovers, with verified out-of-scope follow-ups filed as GitHub issues. Issue
#21 preserves the four implementation work packages for a later quest-plan or
quest-import PR.

Visual realism remains unverified against CARLA. The yard has licensed PBR
surfaces and shadows, but the agent meshes are colored boxes and the scene is a
small generated yard. The first scene quest must replace those stand-ins with
licensed vehicle, robot, and drone assets and record a visual review before the
fleet is promoted as a realistic CARLA replacement.

## Reproduction notes

The throwaway prototypes used the following commands from the worktree. The
prototype sources stay in `.tmp/` by design, so these commands describe the
measurement harness rather than a checked-in reproduction artifact. They assume
the throwaway `.tmp/` harness already exists and are not standalone commands for
a fresh checkout.

```text
nix shell nixpkgs#godot nixpkgs#mesa nixpkgs#vulkan-tools --command bash -lc \
  'cd .tmp && ./wr --max-fps 60 --script fleet.gd -- 16'

cargo build --manifest-path .tmp/bevy/Cargo.toml --target-dir .tmp/bevy-target --release --bin render

cd .tmp && ./gpu ./bevy-target/release/render 16

nix shell nixpkgs#ffmpeg nixpkgs#mesa nixpkgs#libva-utils --command ffmpeg \
  -vaapi_device /dev/dri/renderD129 -f lavfi -i testsrc2=size=1280x720:rate=30 \
  -vf format=nv12,hwupload -c:v h264_vaapi -frames:v 300 -f null -
```

The actual Godot camera runs used the headless Weston compositor and selected
the Radeon render node explicitly. Godot was capped at 60 fps with vsync disabled.
Bevy used a windowless 60 Hz schedule runner. GPU readings came from
`/sys/class/drm/card2/device/gpu_busy_percent` and
`/sys/class/drm/card2/device/mem_info_vram_used`.
