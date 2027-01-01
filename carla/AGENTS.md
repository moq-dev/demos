# CARLA Guidelines

- **Temporary CARLA freeze (delete with `quest/m2/retire-carla.md`):** CARLA is in appliance mode solely until `fleet/` replaces `<moq-carla>` on `moq.dev`. Keep `carla/include/carla_bridge.h` frozen (v1 compat shim in `shared/gpu-bridge/src/ffi/carla.rs`) and `shared/gpu-bridge` excluded from root `Cargo.toml` so `carla/build/` continues to compile inside Debian bullseye without rebuilding UE4.26.
