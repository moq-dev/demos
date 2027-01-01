# [S] Retire standalone pointcloud/ demo after Fleet LiDAR ships

## Goal

Once Fleet ships live on-demand LiDAR point-cloud tracks (`/quest/m2/fleet-sensor-tracks-and-lidar.md`), delete the superseded standalone `pointcloud/` demo (`pointcloud/rs`, `pointcloud/web`) and prune all workspace, CI, smoke, formatting, and doc references so MoQ point-cloud streaming lives in one flagship multi-sensor Fleet showcase.

## Plan

Settled decisions (2026-12-31, maintainer `/quest-plan` Fleet multi-sensor review):
- ✅ Delete standalone `pointcloud/` outright once Fleet ships LiDAR point-cloud tracks (rejected: maintaining a separate local-only pointcloud demo once Fleet demonstrates live LiDAR over MoQ alongside RGB, Thermal, and telemetry overlays).

Implementation guidance:
- Remove the entire `pointcloud/` directory (`pointcloud/rs/`, `pointcloud/web/`, `pointcloud/README.md`).
- Remove `"pointcloud/rs"` from root `Cargo.toml` (`members`) and `"pointcloud/web"` from root `package.json` (`workspaces`), and refresh `Cargo.lock` and `bun.lock`.
- Remove `pointcloud` references from:
  - `justfile` (`pointcloud-producer`, `pointcloud-web`, `pointcloud-smoke`, `_smoke-suite`, `_smoke-pool`, `check-js`, `fuzz-wire`).
  - `shared/build.sh` (or any workspace build script listing `pointcloud/web`).
  - `biome.jsonc` and `shared/invariants/` (including `clock.test.ts` if it checks `pointcloud/web`).
  - `.github/workflows/` (any `pointcloud` smoke/check job entries).
  - `gallery/src/demos.ts` (`local` entry, required by `gallery/src/demos.test.ts`).
  - `README.md`, `VISION.md`, `shared/ui/EMBED.md`, `quest/README.md`, and `quest/m2/README.md`.
- Verify `just ci`, `just check-pack`, and `just smoke-fast` pass cleanly after deletion.

Verification when executing:
- Run `just ci` and `just smoke-fast`.

## Required

- [Add per-agent Fleet sensor manifests, on-demand LiDAR track, and LiDAR-only robots](/quest/m2/fleet-sensor-tracks-and-lidar.md) - supersedes standalone `pointcloud/` by bringing WebGL2 LiDAR point-cloud streaming into Fleet
