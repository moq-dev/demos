# GPU Bridge Guidelines

- **Temporary CARLA freeze (delete with `quest/m2/retire-carla.md`):** Keep `carla/include/carla_bridge.h` and the v1 compat shim in `src/ffi/carla.rs` frozen, and keep `shared/gpu-bridge` as a standalone Cargo workspace excluded from root `Cargo.toml` so CARLA's Debian bullseye container still builds without rebuilding UE4.26. Fleet uses `include/gpu_bridge.h` (v2).
- **Verification:** Run `just gpu-bridge-check` (and `just gpu-bridge-miri` when touching unsafe FFI, protocol, or lease code). On a Linux GPU host, also run `just gpu-bridge-gpu` or `just fleet-bridge-gpu`.
