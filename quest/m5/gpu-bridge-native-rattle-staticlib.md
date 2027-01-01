# [M] Rewrite gpu-bridge as a native Rattle staticlib for Godot

## Goal

Replace the remaining Rust OS, threading, Unix-socket, and C-ABI shell in `shared/gpu-bridge` (`lib.rs`, `server.rs`, `stream.rs`, `source.rs`, `backend.rs`, `ffi.rs`) with a standalone native Rattle `[c]` / `snek ffi --lang c` static library (`rattle/gpu_bridge` -> `libgpu_bridge.a`) linked directly into patched C++17 `-fno-exceptions` Godot 4.7.2 (`fleet/build/default.nix`, `fleet/build/module/fleet_bridge.cpp`), retiring `shared/gpu-bridge/Cargo.toml`, all `shared/gpu-bridge/**/*.rs` files, and the hand-written `gpu_bridge.h` TLS-error ABI.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Migrate `fleet/build/module/fleet_bridge.cpp` directly to `snek ffi --lang c`'s generated C header (`snek_status` + typed out-parameters, compatible with Godot's `-fno-exceptions` C++17 build) rather than preserving the hand-written `gpu_bridge.h` + TLS `gpu_bridge_error()` + `catch_unwind` shim, since `fleet_bridge.cpp` is the sole internal consumer after `retire-carla.md` (rejected: keeping hand-written `extern "C"` TLS glue; using `snek ffi --lang cpp` which requires C++23 exceptions).
- ✅ Require [`fleet-worker-native-rattle-bin.md`](/quest/m5/fleet-worker-native-rattle-bin.md) before deleting `shared/gpu-bridge/` so Rust `fleet/worker/Cargo.toml`'s path dependency on `shared/gpu-bridge` is already gone and the Cargo workspace never breaks mid-migration.

Implementation guidance:
- **Native Rattle `rattle/gpu_bridge` (`rattle/gpu_bridge/`, built via `snek c` / `snek ffi --lang c`):**
  - Build on `rattle/gpu_bridge_core` (`protocol`, `capacity`, `slots`) using Rattle `std`'s proved Linux OS primitives:
    - `std::fs::File::try_lock` (`flock`) + `FileTypeExt::is_socket` stale-socket check + `std::os::unix::net::UnixListener` + `shutdown(Shutdown::Both)` drop wakeup.
    - `std::thread::spawn` listener and per-stream encoder threads, synchronized with `Mutex` and `Condvar::wait_timeout` (preserving the bounded-teardown leak-not-destroy safety invariant from `fleet-gpu-bridge-ipc-cleanup.md`).
    - `std::os::linux::fcntl_getfd` + `OwnedFd` validation and ownership transfer of incoming Vulkan opaque memory/timeline FDs (clearing caller FD slots to `-1` unconditionally, even on failure).
  - Link the native Vulkan/NVENC hardware encoder driver ([`moq-dev/moq#15202`](https://github.com/moq-dev/moq/issues/15202), declared with explicit `imports.axioms` and zero Rust Cargo `staticlib` dependency).
  - Keep conditional MIR proof claims (64-bit Rattle MIR of `rattle/gpu_bridge` + `gpu_bridge_core`, conditional on declared encoder `imports.axioms`) explicitly distinct from tested-only `mir2llvm` lowering, C header bindings, Godot C++ module integration, and Vulkan/NVENC hardware encoding.
- **Godot module & Nix build cutover (`fleet/build/`):**
  - Update `fleet/build/module/{godot_gpu_bridge_module.h,fleet_bridge.cpp,register_types.cpp}` to include the generated `snek ffi --lang c` header and link `libgpu_bridge.a` built via `snek c` in `fleet/build/default.nix` (removing `rustPlatform.buildRustPackage` for `gpu-bridge` and `remove-references-to` for `rustToolchain` in `fleet-godot`).
  - Port the Vulkan standin/GPU integration tests (`shared/gpu-bridge/tests/gpu.rs`, `tests/godot.rs`) to native Rattle or C/Python harness tests covering NVIDIA NVENC and AMD RADV, then delete `shared/gpu-bridge/` Rust sources and remove `shared/gpu-bridge` from root `Cargo.toml` and `justfile`'s `gpu-bridge-miri` / `gpu-bridge-check`.

Verification when executing:
- Prove `rattle/gpu_bridge` cleanly (`snek prove --check`), build `libgpu_bridge.a` via `snek c`, rebuild `.#fleet-godot` and `.#fleet-headless`, and run `just ci` plus Linux GPU verification (`just fleet-bridge-gpu`, `just fleet-smoke`, and `just fleet acceptance` on NVIDIA and AMD RADV).

## Hosts

- linux - requires a Linux GPU host (NVIDIA NVENC and AMD RADV) to build `.#fleet-godot` and verify hardware encoding through the native Rattle `libgpu_bridge.a`

## Waiting

- kixel-ai/snek: [`kixel-ai/snek#929`](https://github.com/kixel-ai/snek/issues/929) (OS-hosted `[c]` / `snek ffi` staticlib support for `std::thread`, `UnixListener`, `flock`, `fcntl_getfd`, and non-Rust C/system-library linking) and [`kixel-ai/snek#930`](https://github.com/kixel-ai/snek/issues/930) (`mir2llvm` hosted Linux syscalls for `listen`, `accept4`, `shutdown`, `flock`, `fcntl_getfd`) land and are pinned in `snek.toml`. Check: `gh issue view 929 --repo kixel-ai/snek --json state` and `gh issue view 930 --repo kixel-ai/snek --json state` both report `CLOSED`.
- moq-dev/moq: [`moq-dev/moq#15202`](https://github.com/moq-dev/moq/issues/15202) (non-Rust Rattle/C `moq-video` Vulkan/NVENC opaque-FD hardware encoder interface) lands and is consumable without Rust `moq-video` / `ash`. Check: `gh issue view 15202 --repo moq-dev/moq --json state` reports `CLOSED`.

## Required

- [Rewrite gpu-bridge protocol, capacity, and slot-lifecycle cores in native Rattle](/quest/m5/gpu-bridge-rattle-core.md) - provides the proved `rattle/gpu_bridge_core` protocol, capacity, and slot-lifecycle crates
- [Rewrite Fleet worker as a standalone native Rattle binary](/quest/m5/fleet-worker-native-rattle-bin.md) - removes `fleet/worker/Cargo.toml`'s path dependency on `shared/gpu-bridge` before deleting `shared/gpu-bridge/`

## Related

- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - final cleanup once all surviving native Rattle components have landed
