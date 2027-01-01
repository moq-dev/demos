# [M] Bootstrap snek workspace and rewrite ExclusiveLease in native Rattle

## Goal

Initialize the `snek` / Rattle workspace in `moq-dev/demos` (root `snek.toml`, Nix dev-shell and package-fileset integration, `just check-rattle`, CI wiring, and fail-closed `snek.toml` invariant checks in `shared/invariants/published.ts`) and land the first production native Rattle crate—`rattle/demos_lease`, proving `ExclusiveLease`'s arbitration, watchdog/idle expiry, takeover vs disconnect, and E-stop invariants in 64-bit Rattle (matching `shared/rs/tests/model.rs`) and replacing `shared/rs/src/lease.rs` via transitional `mir2rs`.

## Plan

Decided 2027-01-01 (Orchestrator, `/quest-plan` Rattle/`snek` rewrite):
- ✅ Pair `snek` workspace bootstrap with the first real proved crate (`rattle/demos_lease`, replacing `shared/rs/src/lease.rs`, 178 LOC) so the full proving, MIR-freshness, `mir2rs`, Nix fileset, and CI pipeline is exercised on production code (`shared/rs/tests/model.rs` and `shared/rs/tests/teleop.rs`) in one `[M]` PR rather than landing a throwaway hello-world scaffold (rejected: empty scaffold PR; bundling `ViewerFollower` into the bootstrap PR).

Implementation guidance:
- **Root `snek.toml` and toolchain wiring:**
  - Create root `snek.toml` pinning the current `snek` release (`>= snek-v0.3.0`) and its three proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin` with `compiler`, `stdlib`, and `manifest` hashes) plus `repository = "moq-dev/demos"` and `mir-url = "https://mir.moq.dev"` (matching `moq-dev/kodecs`'s `snek.toml`, omitting deprecated `crates-dir` per `kixel-ai/snek#825`). Wave 1 crates depend only on Rattle `core`/`alloc` and each other, with zero `[external]` `moq-dev/moq` checkouts.
  - Wire the pinned `snek` binary into `flake.nix` (and `.github/workflows/check.yml`), and add `just check-rattle` (verifying MIR freshness and proving changed/all Rattle crates on proving hosts) and `just prove` recipes to `justfile`, hooked into `just check`.
  - Extend `shared/invariants/published.ts` (and its tests) to inspect `snek.toml` `[external.*]` entries and fail closed on any local path or unapproved `moq-dev/moq` git checkout (preserving `AGENTS.md`'s published-upstream invariant without loosening it; Wave 2's consumption of published `moq-dev/moq` Rattle packages will be governed by [`moq-dev/moq#15201`](https://github.com/moq-dev/moq/issues/15201)).
- **Native Rattle `rattle/demos_lease` (`rattle/demos_lease/snek.toml`, `src/`, `specs/`, `proofs/`):**
  - Port `shared/rs/src/lease.rs`'s `ExclusiveLease`, `LeaseCommand`, `AcceptResult`, `Parked`, and `Holder` into `#![never_panics]` native Rattle operating on explicit monotonic microsecond timestamps (`u64`) and `u64` durations (`watchdog_us`, `idle_us`), removing any direct `kio::clock::Instant` coupling from the pure core.
  - Prove in 64-bit Rattle (zero new axioms, zero `unproved` modules), covering every invariant exercised by the proptest reference model in `shared/rs/tests/model.rs`:
    - Panic-freedom on all transitions (`accept`, `expire`, `release`, `left`, `pilot`, `estopped`).
    - Lease exclusivity: at most one pilot holds the lease; commands from any non-holder are rejected while a live holder exists.
    - Idle/parked non-reclaim: an idle pilot's repeated command (including mixed stop-and-motion commands ignored while E-stopped) cannot reclaim a free lease until a distinct command arrives or the viewer disconnects/is replaced.
    - Takeover safety: `Departure::Replaced` never immediately frees an active lease (preventing a takeover from acting as a release) and never re-parks the replaced holder when it expires.
    - `AcceptResult` consistency: `accept` always checks expiry before applying a new command, and dropping a holder clears its `estopped` state.
- **Transitional `mir2rs` cutover & Nix package wiring (`shared/rs/src/lease.rs`, `boy/rs/default.nix`, `fleet/build/default.nix`, `.github/workflows/check.yml`):**
  - Emit the `mir2rs` Rust crate for `rattle/demos_lease` (committed `mir/sources.sha256` + uploaded MIR to `mir.moq.dev`), add the generated crate to root `Cargo.toml` workspace members, keep `moq-demos-common`'s public `ExclusiveLease<Id>` API intact as a thin typed wrapper over `demos_lease`, and delete the hand-written state machine in `shared/rs/src/lease.rs`.
  - Update `boy/rs/default.nix` (`lib.fileset.unions`) and `fleet/build/default.nix` (`fleet-worker` fileset) so every generated `mir2rs` crate under `rattle/` that `shared/rs` or workspace members depend on is included in the Nix build sandbox, and add `rattle/` and `snek.toml` to the `boy` path filter in `.github/workflows/check.yml:30-31` so Rattle edits always trigger the `boy-package` job.
  - Keep `shared/rs/tests/model.rs`, `shared/rs/tests/teleop.rs`, and all workspace consumers (`fleet/worker`, `stage/godot/rs`) passing unchanged.

Verification when executing:
- Prove `rattle/demos_lease` cleanly (`snek prove --check`), upload MIR, run `just ci`, confirm `just check-invariants` refuses a local or `moq` git `[external]` entry in `snek.toml`, and build `nix build --no-link .#moq-boy .#fleet-worker` on Linux to verify both Nix package sandboxes stay green.

## Hosts

- linux - proves `rattle/demos_lease` natively, runs `just ci`, and builds `.#moq-boy` + `.#fleet-worker`

## Related

- [Rewrite ViewerFollower scheduler core in native Rattle](/quest/m5/viewer-follower-rattle-core.md) - next `shared/rs` pure state-machine port built on this workspace
- [Retire Rust workspace, Cargo, and mir2rs after native Rattle cutover](/quest/m5/retire-rust-workspace.md) - eventually removes the transitional `[rs]` `mir2rs` glue and `shared/rs` wrapper
