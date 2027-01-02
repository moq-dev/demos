# m5: Rattle/snek rewrite and full Rust retirement

## Goal

Move every surviving Rust component in `moq-dev/demos` onto proven native Rattle via `snek` and retire the Rust/Cargo workspace completely—leaving `moq-dev/demos` with zero `.rs` files (pure Rattle + TypeScript/Web + Python/GDScript/C++ Godot module).

Non-goals:
- Rewriting retiring stacks: `shared/gpu-bridge/src/ffi/carla.rs` + `cdylib` retire in [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md).
- Publishing crates.io packages via `mir2rs`: all five Rust crates in `moq-dev/demos` have `publish = false` (only `@moq/demo-*` npm packages are published), so `mir2rs` is strictly a transitional bridge during Wave 1 and gets removed in the final workspace retirement quest.
- Rewriting browser TypeScript/WebGL2 renderers (`fleet/web`, `stage/web`, `hang/app`, `boy/web`, `voice`) or Godot's C++ Vulkan callback hook (`fleet/build/module/fleet_bridge.cpp`). There are 0 Rust WASM or Rust WebGPU crates in `moq-dev/demos`.
- Prematurely rewriting on-hold Stage code: `stage-wire-and-teleop-rattle-core.md` waits on `m3`'s local-GPU scene hold (or Wave 2 activation) so zero effort is spent if `stage/` retires instead.

## Plan

### Inventory of all 64 `.rs` files (5 crates, 18,879 LOC)

| Crate | Path | `.rs` files / LOC | `publish` | Disposition |
| --- | --- | ---: | --- | --- |
| `moq-demos-common` | `shared/rs` | 8 / 1,822 | `false` | Wave 1: `rattle/demos_lease` (transitions proved) + `rattle/demos_follower` (scheduler and indexes proved); Wave 2: `rattle/demos_runtime` (`demos-runtime-rattle-helpers.md` for `DemandGate` + CLI) + delete `shared/rs/` in `retire-rust-workspace.md` |
| `gpu-bridge` | `shared/gpu-bridge` | 20 / 7,465 | `false` | `ffi/carla.rs` + `cdylib` retire in [`retire-carla.md`](/quest/m2/retire-carla.md); Wave 1: `rattle/gpu_bridge_core` (`gpu-bridge-rattle-core.md`); Wave 2: native Rattle `libgpu_bridge.a` (`gpu-bridge-native-rattle-staticlib.md`) |
| `moq-boy` | `boy/rs` | 12 / 2,916 | `false` | Wave 1: `rattle/boy_core` (transitions proved); Wave 2: native Rattle binary + permissive C/Rattle emulator cores (`boy-native-rattle-bin.md`) |
| `moq-fleet-worker` | `fleet/worker` | 15 / 4,112 | `false` | Wave 1: `rattle/fleet_core` (`fleet-worker-rattle-core.md`); Wave 2: native Rattle binary (`fleet-worker-native-rattle-bin.md`) |
| `moq-stage-godot` | `stage/godot/rs` | 9 / 2,564 | `false` | Wave 1 (held on `m3`): `rattle/stage_core` (`stage-wire-and-teleop-rattle-core.md`); Wave 2: native Rattle binary (`stage-godot-native-rattle-bin.md`) |

### Two-wave migration strategy

- **Wave 1 (unblocked now for `shared/rs` and `boy/rs`; sequenced after `m2` CARLA/IPC for `shared/gpu-bridge` and `fleet/worker`; held on `m3` for `stage/godot/rs`):** Bootstrap `snek` in `moq-dev/demos` and rewrite every active pure protocol, wire codec, validator, admission, slot-lifecycle, and teleop state machine in native Rattle (`rattle/*`), proved by Rattle's 64-bit MIR prover and consumed from the existing Rust binaries via transitional `mir2rs`. Wave 1 starts before Wave 2 clears because `m5` ranks behind `m2`/`m4` (never starving active feature/cutover work), immediately replaces proptest/Miri state machines with formal 64-bit MIR proofs, and keeps all Wave 2 upstream dependencies tracked by open issues below. Every Wave 1 crate must prove non-tautological domain safety invariants (not 1-to-1 transcriptions), exercise exported transitions through `snek`'s MIR interpreter (`calls` / `interpreted` cases rather than blanket `no-interp-reason`), and avoid wrapping trivial 1-line host predicates (`playback.rt`-style) behind `mir2rs` FFI before Wave 2. Track upstream `mir2rs` bloat reductions in [`kixel-ai/snek#994`](https://github.com/kixel-ai/snek/issues/994) (shared `rt.rs`/`simd.rs`) and [`kixel-ai/snek#998`](https://github.com/kixel-ai/snek/issues/998) (external build-time/Nix `mir.rs` generation), plus checked `rt::must` in [`kixel-ai/snek#995`](https://github.com/kixel-ai/snek/issues/995).
- **Wave 2 (gated on tracked upstream `kixel-ai/snek` and `moq-dev/moq` issues):** Port shared `DemandGate` + CLI helpers (`rattle/demos_runtime`), replace each surviving Rust binary (`moq-fleet-worker`, `moq-stage-godot`, `moq-boy`) and Godot's statically linked `libgpu_bridge.a` (`shared/gpu-bridge`, sequenced after `fleet-worker-native-rattle-bin.md` drops the Rust `gpu-bridge` path dep) with standalone native Rattle artifacts built directly by `snek`, then delete `shared/rs/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `rustc`/`mir2rs` completely.

### Upstream capabilities verified & tracked

- [`kixel-ai/snek#929`](https://github.com/kixel-ai/snek/issues/929): OS-hosted `[c]` / `snek ffi` libraries (`std::thread`, `UnixListener`, `flock`, `fcntl_getfd`, `clock_gettime`) and non-Rust C/system-library linking (no Cargo `staticlib` required) — required to link native Rattle `libgpu_bridge.a` directly into C++17 `-fno-exceptions` Godot 4.7.2.
- [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930): Wire remaining proved `kixel-ai/rattle` `std::os::linux` syscalls (`listen`, `connect`, `accept`/`accept4`, `shutdown`, `getsockname`/`getpeername`, `getsockopt_*`/`setsockopt_*`, `flock`, `fcntl_*`, `poll`/`ppoll`, `epoll_*`, `eventfd2`, `timerfd_*`, `signalfd4`, `rt_sigprocmask_block`) into `mir2llvm`'s `hosted.rs` / `hosted.c`.
- [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201): Published/pinned native Rattle MoQ client/origin/broadcast/track/JSON/catalog runtime (building on `#14982`, `#14983`, `#13783`, `#15067`).
- [`moq-dev/moq#15202`](https://github.com/moq-dev/moq/issues/15202): Non-Rust Rattle/C media producer APIs for `moq-video` (Vulkan/NVENC opaque-FD and OpenH264) and `moq-audio` (Opus).
- Additional existing upstream tracking: [`kixel-ai/snek#869`](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` C source/library linking for hosted executables), [`kixel-ai/rattle#10`](https://github.com/kixel-ai/rattle/issues/10) / [`kixel-ai/snek#597`](https://github.com/kixel-ai/snek/issues/597) (`io_uring`/`SCM_RIGHTS`).

### Proven vs validated vs tested boundaries

- **Proven (64-bit Rattle MIR):** Every `rattle/*` crate's panic-freedom, bounds, monotonic timestamps, lease exclusivity, admission/slot-lifecycle invariants, and acyclic scene validation (conditional on explicit `imports.axioms` where Wave 2 links foreign C GPU/codec/emulator libraries).
- Boy keeps the input queue, player and vote maps in Rattle. The proofs cover their park transitions, invalid controller eviction, quorum, button union, latency bounds and tick ordering. Rust supplies path identities, command decoding and limits, clock samples, track observations and the JSON and console bindings. Tests cover this composition.
- The lease transition proof assumes correct viewer and motion equality and a parked record for the requesting viewer. Rust currently binds the pilot, compares the full viewer key and motion, and maintains the per-viewer map. The model tests cover that composition. Prove these bindings and storage when moving the callers to native Rattle.
- The follower proof covers the slot count, cancellation and watch lifetimes, FIFO order and both indexes across events on path handles. The Rust adapter binds those handles to live paths and drives the MoQ and Tokio resources. The model tests cover that composition.
- **Validated (`mir2llvm-tv` pre-`opt` where applicable):** MIR-to-LLVM translation before `opt` for covered native targets and C wrappers.
- **Tested only:** `mir2rs` generated Rust and `rustc` (transitional Wave 1), LLVM `opt`/`llc`/linking, C/C++ Godot module (`fleet_bridge.cpp`), foreign GPU/codec/emulator libraries, Nix closures, and real-relay browser/GPU smokes.

### Decisions

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Place the Rattle/`snek` migration in milestone `m5` split into 12 landable `[S]`/`[M]` quests across Wave 1 (proved cores via transitional `mir2rs`) and Wave 2 (shared `DemandGate`/CLI runtime helpers, native Rattle binaries/`libgpu_bridge.a`, and Rust workspace retirement), excluding retiring `carla.rs`, holding `stage-wire-and-teleop-rattle-core.md` on `m3`'s local-R&D hold, sequencing `gpu-bridge`/`fleet/worker` quests after `m2`'s CARLA/IPC/LiDAR refactors, and tracking every Wave 2 upstream blocker with explicit GitHub issues (rejected: monolithic `[XL]` per-demo rewrites; rewriting retiring CARLA v1 shims or on-hold Stage code ahead of `m3`; editing `VISION.md` or `AGENTS.md` in this planning PR).
- ✅ Replace `shared/gpu-bridge/include/gpu_bridge.h` + TLS `gpu_bridge_error()` + `catch_unwind` with `snek ffi --lang c`'s generated C header in `fleet/build/module/fleet_bridge.cpp` once CARLA retires (compatible with Godot's `-fno-exceptions` C++17 module; rejected: keeping hand-written `gpu_bridge.h` TLS error ABI; using `snek ffi --lang cpp` which requires C++23 exceptions).
- ✅ Replace `boy/rs`'s Rust `boytacean` with MIT-licensed C11 `SameBoy` linked via `[foreign.hosted]` + `imports.axioms`, and leave the NES core selection open for verification of a permissively licensed (MIT/BSD/Apache-2.0/ISC) C core or lean native Rattle core matching `boy/rs/src/emulator/nes.rs`'s test suite (rejected: linking LGPL C++ `QuickNES` or GPLv2 `FCEUmm`; keeping Rust `boytacean`/`tetanes-core` behind a Cargo `staticlib`).
