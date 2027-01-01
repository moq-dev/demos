# m5: Rattle/snek rewrite and full Rust retirement

## Goal

Move every surviving Rust component in `moq-dev/demos` onto proven native Rattle via `snek` and retire the Rust/Cargo workspace completely—leaving `moq-dev/demos` with zero `.rs` files (pure Rattle + TypeScript/Web + Python/GDScript/C++ Godot module).

Non-goals:
- Rewriting retiring stacks: `pointcloud/rs` (14 `.rs` files) retires in [`/quest/m2/retire-pointcloud.md`](/quest/m2/retire-pointcloud.md) once Fleet LiDAR ships, and `shared/gpu-bridge/src/ffi/carla.rs` + `cdylib` retire in [`/quest/m2/retire-carla.md`](/quest/m2/retire-carla.md).
- Publishing crates.io packages via `mir2rs`: all six Rust crates in `moq-dev/demos` have `publish = false` (only `@moq/demo-*` npm packages are published), so `mir2rs` is strictly a transitional bridge during Wave 1 and gets removed in the final workspace retirement quest.
- Rewriting browser TypeScript/WebGL2 renderers (`fleet/web`, `stage/web`, `hang/app`, `boy/web`, `voice`) or Godot's C++ Vulkan callback hook (`fleet/build/module/fleet_bridge.cpp`). There are 0 Rust WASM or Rust WebGPU crates in `moq-dev/demos`.
- Writing Game Boy Color or NES emulators from scratch in Rattle: `moq-boy` replaces its Rust emulator crates (`boytacean`, `tetanes-core`) with clean C emulator cores linked via `snek` `[foreign.hosted]` and verified `imports.axioms`.

## Plan

### Inventory of all 77 `.rs` files (6 crates, 19,919 LOC)

| Crate | Path | `.rs` files / LOC | `publish` | Disposition |
| --- | --- | ---: | --- | --- |
| `moq-pointcloud` | `pointcloud/rs` | 14 / 1,978 | `false` | **Retires in `m2`** ([`retire-pointcloud.md`](/quest/m2/retire-pointcloud.md) after [`fleet-sensor-tracks-and-lidar.md`](/quest/m2/fleet-sensor-tracks-and-lidar.md) / PR `#188`) — do not rewrite |
| `moq-demos-common` | `shared/rs` | 8 / 1,810 | `false` | Wave 1: `rattle/demos_lease` (`bootstrap-snek-workspace.md`) + `rattle/demos_follower` (`viewer-follower-rattle-core.md`); Wave 2: remaining async/CLI shell deleted in `retire-rust-workspace.md` |
| `gpu-bridge` | `shared/gpu-bridge` | 20 / 5,863 | `false` | `ffi/carla.rs` + `cdylib` retire in [`retire-carla.md`](/quest/m2/retire-carla.md); Wave 1: `rattle/gpu_bridge_core` (`gpu-bridge-rattle-core.md`); Wave 2: native Rattle `libgpu_bridge.a` (`gpu-bridge-native-rattle-staticlib.md`) |
| `moq-boy` | `boy/rs` | 12 / 2,916 | `false` | Wave 1: `rattle/boy_core` (`boy-rattle-core.md`); Wave 2: native Rattle binary + C emulator cores (`boy-native-rattle-bin.md`) |
| `moq-fleet-worker` | `fleet/worker` | 14 / 4,790 | `false` | Wave 1: `rattle/fleet_core` (`fleet-worker-rattle-core.md`); Wave 2: native Rattle binary (`fleet-worker-native-rattle-bin.md`) |
| `moq-stage-godot` | `stage/godot/rs` | 9 / 2,562 | `false` | Wave 1: `rattle/stage_core` (`stage-wire-and-teleop-rattle-core.md`); Wave 2: native Rattle binary (`stage-godot-native-rattle-bin.md`) |

### Two-wave migration strategy

- **Wave 1 (unblocked now for `shared/rs`, `boy/rs`, `stage/godot/rs`; sequenced after `m2` CARLA/IPC/LiDAR for `shared/gpu-bridge` and `fleet/worker`):** Bootstrap `snek` in `moq-dev/demos` and rewrite every pure protocol, wire codec, validator, admission, slot-lifecycle, and teleop state machine in native Rattle (`rattle/*`), proved by Rattle's 64-bit MIR prover and consumed from the existing Rust binaries via transitional `mir2rs`. This immediately upgrades proptest/Miri state machines into formal 64-bit MIR proofs without blocking on upstream native-Rattle MoQ transport/media APIs.
- **Wave 2 (gated on verified upstream `kixel-ai/snek` and `moq-dev/moq` capabilities):** Replace each surviving Rust binary (`moq-fleet-worker`, `moq-stage-godot`, `moq-boy`) and Godot's statically linked `libgpu_bridge.a` (`shared/gpu-bridge`) with standalone native Rattle artifacts built directly by `snek` (`mir2llvm` / verified x86-64), then delete `shared/rs/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `rustc`/`mir2rs` completely.

### Upstream capabilities verified & filed

- [`kixel-ai/snek#929`](https://github.com/kixel-ai/snek/issues/929): OS-hosted `[c]` / `snek ffi` libraries (`std::thread`, `UnixListener`, `flock`, `fcntl_getfd`, `clock_gettime`) and non-Rust C/system-library linking (no Cargo `staticlib` required) — required to link native Rattle `libgpu_bridge.a` directly into C++17 `-fno-exceptions` Godot 4.7.2.
- [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930): Wire remaining proved `kixel-ai/rattle` `std::os::linux` syscalls (`listen`, `connect`, `accept`/`accept4`, `shutdown`, `getsockname`/`getpeername`, `getsockopt_*`/`setsockopt_*`, `flock`, `fcntl_*`, `poll`/`ppoll`, `epoll_*`, `eventfd2`, `timerfd_*`, `signalfd4`, `rt_sigprocmask_block`) into `mir2llvm`'s `hosted.rs` / `hosted.c`.
- Existing tracked upstream prerequisites: [`kixel-ai/snek#869`](https://github.com/kixel-ai/snek/issues/869) (`[foreign.hosted]` C source/library linking for hosted executables), [`kixel-ai/rattle#10`](https://github.com/kixel-ai/rattle/issues/10) / [`kixel-ai/snek#597`](https://github.com/kixel-ai/snek/issues/597) (`io_uring`/`SCM_RIGHTS`), and native Rattle `moq-dev/moq` client/media/codec interfaces (`moq-net`, `moq-tokio`, `moq-json`, `moq-mux`, `moq-video`, `moq-audio`).

### Proven vs validated vs tested boundaries

- **Proven (64-bit Rattle MIR):** Every `rattle/*` crate's panic-freedom, bounds, monotonic timestamps, lease exclusivity, admission/slot-lifecycle invariants, and acyclic scene validation (conditional on explicit `imports.axioms` where Wave 2 links foreign C GPU/codec/emulator libraries).
- **Validated (`mir2llvm-tv` pre-`opt` where applicable):** MIR-to-LLVM translation before `opt` for covered native targets and C wrappers.
- **Tested only:** `mir2rs` generated Rust and `rustc` (transitional Wave 1), LLVM `opt`/`llc`/linking, C/C++ Godot module (`fleet_bridge.cpp`), foreign GPU/codec/emulator libraries, Nix closures, and real-relay browser/GPU smokes.

### Decisions

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Place the Rattle/`snek` migration in a dedicated `m5` milestone split into 11 landable `[S]`/`[M]` quests across Wave 1 (proved cores via transitional `mir2rs`) and Wave 2 (native Rattle binaries/`libgpu_bridge.a` + Rust workspace retirement), excluding retiring `pointcloud/rs` and `carla.rs` and sequencing `gpu-bridge`/`fleet/worker` quests after `m2`'s CARLA/IPC/LiDAR refactors (rejected: monolithic `[XL]` per-demo rewrites; rewriting retiring `pointcloud/rs` or CARLA v1 shims; blocking Wave 1 proofs on Wave 2's upstream native Rattle `moq-dev/moq` client/media APIs; editing `VISION.md` or `AGENTS.md` ahead of maintainer agreement).
- ✅ Replace `shared/gpu-bridge/include/gpu_bridge.h` + TLS `gpu_bridge_error()` + `catch_unwind` with `snek ffi --lang c`'s generated C header in `fleet/build/module/fleet_bridge.cpp` once CARLA retires (so Godot's `-fno-exceptions` C++17 module calls the Rattle staticlib cleanly with zero hand-written C ABI shim; rejected: preserving hand-written `gpu_bridge.h` TLS error ABI; using `snek ffi --lang cpp` which requires C++23 exceptions).
- ✅ Replace `boy/rs`'s third-party Rust emulator crates (`boytacean`, `tetanes-core`) with battle-tested C emulator cores (e.g. MIT-licensed `SameBoy` C for GB/GBC and a clean C NES core) linked via `snek` `[foreign.hosted]` + `imports.axioms` in Wave 2 (rejected: authoring full GBC + NES hardware emulators from scratch in Rattle inside a demo showcase repo; keeping Rust `boytacean`/`tetanes-core` behind a Cargo `staticlib`).
