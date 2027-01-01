# [M] Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle

## Goal

Initialize the `snek` / Rattle workspace in `moq-dev/demos` (root `snek.toml`, Nix dev-shell integration, `just check-rattle`, CI wiring, and published-dependency invariants for `snek.toml` `[external]` pins) and land the first production native Rattle crate—`rattle/demos_lease`, proving `ExclusiveLease`'s arbitration, watchdog/idle expiry, takeover vs disconnect, and E-stop invariants in 64-bit Rattle and replacing `shared/rs/src/lease.rs` via transitional `mir2rs`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Pair `snek` workspace bootstrap with the first real proved crate (`rattle/demos_lease`, replacing `shared/rs/src/lease.rs`, 178 LOC) so the full proving, MIR-freshness, `mir2rs`, and CI pipeline is exercised on production code (`shared/rs/tests/teleop.rs`) in one `[M]` PR rather than landing a throwaway hello-world scaffold (rejected: empty scaffold PR; bundling `ViewerFollower` into the bootstrap PR).

Implementation guidance:
- **Root `snek.toml` and toolchain wiring:**
  - Create root `snek.toml` pinning the current `snek` release (`>= snek-v0.3.0`) and its three proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin` with `compiler`, `stdlib`, and `manifest` hashes) plus `repository = "moq-dev/demos"` and `mir-url = "https://mir.moq.dev"` (matching `moq-dev/kodecs`'s `snek.toml`, omitting deprecated `crates-dir` per `kixel-ai/snek#825`).
  - Wire the pinned `snek` binary into `flake.nix` (and `.github/workflows/check.yml`), and add `just check-rattle` (verifying MIR freshness and proving changed/all Rattle crates on proving hosts) and `just prove` recipes to `justfile`, hooked into `just check`.
  - Extend `shared/invariants/published.ts` (and its tests) to inspect `snek.toml` `[external.*]` entries and refuse local paths or non-pinned `moq-dev/moq` checkouts—preserving `AGENTS.md`'s published-upstream invariant across Rattle manifests as well as Cargo/npm/Python.
- **Native Rattle `rattle/demos_lease` (`rattle/demos_lease/snek.toml`, `src/`, `specs/`, `proofs/`):**
  - Port `shared/rs/src/lease.rs`'s `ExclusiveLease`, `LeaseCommand`, `AcceptResult`, `Parked`, and `Holder` into `#![never_panics]` native Rattle operating on explicit monotonic microsecond timestamps (`u64`) and `u64` durations (`watchdog_us`, `idle_us`), removing any direct `kio::clock::Instant` coupling from the pure core.
  - Prove in 64-bit Rattle (zero new axioms, zero `unproved` modules):
    - Panic-freedom on all transitions (`accept`, `expire`, `release`, `left`, `pilot`, `estopped`).
    - Lease exclusivity: at most one pilot holds the lease; commands from any non-holder are rejected while a live holder exists.
    - Idle/parked non-reclaim: an idle pilot's repeated command (including motion ignored while E-stopped) cannot reclaim a free lease until a distinct command arrives or the viewer disconnects/is replaced.
    - Takeover safety: `Departure::Replaced` never immediately frees an active lease (preventing a takeover from acting as a release) and never re-parks the replaced holder when it expires.
    - `AcceptResult` consistency: `accept` always checks expiry before applying a new command, and dropping a holder clears its `estopped` state.
- **Transitional `mir2rs` cutover in `shared/rs/src/lease.rs`:**
  - Emit the `mir2rs` Rust crate for `rattle/demos_lease` (committed `mir/sources.sha256` + uploaded MIR to `mir.moq.dev`), keep `moq-demos-common`'s public `ExclusiveLease<Id>` API intact as a thin typed wrapper over `demos_lease` converting `kio::clock::Instant` / `Duration` and `Viewer` / `Id`, and delete the duplicated hand-written state machine in `shared/rs/src/lease.rs`.
  - Keep `shared/rs/tests/teleop.rs` (proptest suite) and all workspace consumers (`fleet/worker`, `stage/godot/rs`) passing unchanged.

Verification when executing:
- Prove `rattle/demos_lease` cleanly (`snek prove --check`), upload MIR if needed, and run `just ci` on `x86_64-linux` / `aarch64-linux` (and verify `just check-invariants` refuses a local `[external]` path in `snek.toml`).

## Hosts

- linux - proves `rattle/demos_lease` natively and runs the full `just ci` Rust + Rattle gate

## Related

- [Rewrite ViewerFollower scheduler core in native Rattle](/quest/m5/viewer-follower-rattle-core.md) - next `shared/rs` pure state-machine port built on this workspace
- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - eventually removes the transitional `[rs]` `mir2rs` glue and `shared/rs` wrapper
