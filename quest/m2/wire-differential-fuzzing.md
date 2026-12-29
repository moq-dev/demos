# [M] Add cross-language differential and property tests for wire protocols

## Goal

Prove byte-for-byte wire agreement and hostile-input rejection across every multi-language protocol boundary in `demos`—`stage/` (Rust `stage/godot/rs`, Python `stage/mujoco`, TypeScript `stage/web`), `pointcloud/` (Rust `pointcloud/rs`, TypeScript `pointcloud/web`), and `fleet/` (Rust `fleet/worker`, TypeScript `fleet/web`, and `fleet/sim` NDJSON IPC)—using deterministic seeded property/differential test suites that run fast offline in `just ci` and accept a larger iteration budget via env var on demand.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/verification audit):
- ✅ Split property/fuzz verification into two parallel `[M]` quests—this quest for cross-language wire differential/property tests and [`state-machine-ffi-fuzzing.md`](/quest/m2/state-machine-ffi-fuzzing.md) for lease/demand state machines, C-FFI, and Worker security oracles—rather than one `[L]` monolith.

Implementation guidance:
- **`stage/` 3-language differential property suite (`stage/godot/rs`, `stage/mujoco`, `stage/web`):**
  - Build on the static golden-vector hardening landed in PR #88 by adding seeded property-based tests (`proptest` in Rust, `hypothesis` in Python, `fast-check` in TypeScript) plus a shared deterministic corpus generator (or cross-language CLI/test driver) covering:
    - Arbitrary valid `StateFrame`s (0..N entities/cameras, quaternion hemisphere flips `q` vs `-q`, values near `±1/32767` rounding boundaries, delta displacement `0.0005 m` and rotation `0.05°` thresholds, revision/timestamp extremes).
    - Mutated/hostile binary frames (bit flips, truncations, trailing bytes, count overflows, NaN/Inf/subnormal floats, `-32768` and zero quaternions, duplicate/unknown IDs, reserved/flag bit flips).
  - Assert all three implementations encode byte-for-byte identically for the same inputs and agree 100% on accept vs. reject for every generated valid and hostile payload.
- **`pointcloud/` Rust ↔ TypeScript binary tile conformance (`pointcloud/rs`, `pointcloud/web`):**
  - Add shared golden vectors (valid multi-LOD frames + hostile frames: bad version/flags/reserved, point-count overflow, truncation, trailing bytes, quantization corner values `0` and `65535`) loaded by both `pointcloud/rs/src/wire/test.rs` and `pointcloud/web/src/wire.test.ts`.
  - Add `proptest` (Rust) and `fast-check` (TS) round-trip + hostile-buffer tests proving quantization bounds, zero panics/OOB reads, and exact header/record parsing.
- **`fleet/` NDJSON IPC & MoQ JSON schema conformance (`fleet/worker`, `fleet/web`, `fleet/sim`):**
  - Add shared golden fixtures (valid + hostile `pose`, `control` for `car`/`robot`/`drone`, `release`, `estop`, `respawn`, `park`, and `fleet/status` snapshots) validated by both `fleet/worker` (Rust) and `fleet/web` (TypeScript), plus `fleet/sim` if present.
  - Add `proptest` / `fast-check` property tests verifying strict axis clamping (`[-1, 1]` / `[0, 1]`), non-finite float rejection, oversized-line/malformed-JSON rejection, and `cmd_seq` echo integrity.
- **Keep `just ci` fast and deterministic:** Pin default seeds and modest case counts (e.g., 64–256 cases per property) so `just ci` stays fast and flake-free, while honoring an env var (e.g., `PROPTEST_CASES` / `FUZZ_CASES`) for deep stress runs.
- **Verification:** Run `just ci` and confirm all Rust, Python, and TypeScript property/differential suites execute and pass with zero warnings.

## Related

- [Add property-based state-machine, C-FFI, and Worker security oracles](/quest/m2/state-machine-ffi-fuzzing.md) - companion property/fuzz suite for stateful leases, FFI, and Workers
- [Build realistic Godot 4 PBR fleet scene with 16+ cars, drones, and robots](/quest/m2/fleet/scene.md) - owns `fleet/sim` NDJSON producer side
