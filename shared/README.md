# Shared packages & scripts

Code shared across multiple demos in this repository.

```text
├── gpu-bridge/  # Rust Vulkan image slots, hardware H.264 encoding and Unix socket for CARLA and Fleet
├── rs/      # moq-demos-common — viewer discovery, control leases, and demand parking
├── test/    # Embed contract, DOM harness, private relay, teardown, and Chromium launch options for the live smokes (`just smoke`)
├── ui/      # @moq/demo-ui — EmbedElement base, Midnight Tide theme, DOM/formatting/sparkline/Vite helpers
└── python/  # Shared Python virtualenv, loader wrapper, and rootless systemd user-service installer
```

## GPU bridge

Run `just gpu-bridge-check` for offline checks and `just gpu-bridge-gpu` on
Linux with NVIDIA NVENC or AMD RADV. `just gpu-bridge-miri` runs the FFI config,
lease and protocol tests under Miri. See [Fleet](../fleet/README.md) for
backend selection and worker startup, and [CARLA](../carla/README.md) for
the v1 appliance build.

## Rust helpers (`moq-demos-common`)

Use [`ViewerFollower`](rs/src/viewer.rs) on a viewer prefix and [`DemandGate`](rs/src/demand.rs) on the output tracks that should wake a producer. For exclusive control, scope the follower to one agent, key [`ExclusiveLease`](rs/src/lease.rs) by the resolved viewer, and call `expire` on simulation ticks. `accept` also expires a lapsed lease, so when its `AcceptResult` reports `expired`, release the agent before forwarding the command, which was only accepted if `applied`. Motion during an emergency stop feeds the watchdog but never postpones idle handback. Pass only sanitized motion values to `Motion`. Exclude timestamps and sequence numbers so heartbeats cannot prevent idle handback.

`max_viewers` bounds concurrent reads, while total tracked paths (active readers, waiting queue entries, and finished-path watches) are capped at `1024` for `None` or `max(256, 4 * max_viewers)` for `Some(_)`. A viewer whose `read` returns gives up its slot, even while still announced, and queues again once another publisher takes over its path (unless its finished watch was evicted at the tracked-path cap). At the tracked-path cap, the oldest finished watch is evicted first; when every entry is active or waiting, excess announcements are rejected in O(1) and recovered round-robin once capacity frees or finished watches become reclaimable, with live arrivals deferred to the sweep while overflow is latched.

Lease readers should read the `control` track in order with `moq_json::snapshot::Consumer::next` and `Config.delay` set to 250 ms, matching the publisher's maximum age. Reading only the latest snapshot can skip a one-shot command followed closely by a heartbeat.

Binaries that flatten moq-tokio's client config start with [`cli::parse`](rs/src/cli.rs), then refuse released flag spellings with `cli::check_deprecated`.

Run `cargo test -p moq-demos-common` to check the crate.

## Web UI (`@moq/demo-ui`)

[`@moq/demo-ui/control`](ui/src/control.ts) exports `ControlPublisher` for input snapshots on a borrowed origin and `LeaseClient` for exclusive control with 250 ms heartbeats. Keep an emergency stop in the continuous snapshot until the server confirms it.

See [`ui/EMBED.md`](ui/EMBED.md) for the custom-element embed contract, shared CSS tokens, connection lending, and how to add a new embeddable demo.

Checks:

```bash
bun run --cwd shared/ui check
bun run --cwd shared/ui test
```

## Python helpers (`shared/python/`)

- `venv.sh <demo-dir>` — creates or refreshes `.venv` with `uv` and installs the demo package editable. Use `--python 3.13` to override the 3.12 default and repeat `--extra video` or `--extras video,audio` for optional dependencies.
- `python.sh <demo-dir> <name> ...` — runs the demo's `.venv/bin/python` with `LD_LIBRARY_PATH` (on Linux/Nix) and `SSL_CERT_FILE` configured for manylinux wheels. Rerun `venv.sh` after editing `pyproject.toml` or if setup was interrupted.
- `systemd/install-user-service.sh` — templates and installs rootless systemd user units and prints the `*.env` setup path.
