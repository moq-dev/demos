# Shared packages & scripts

Code shared across multiple demos in this repository.

```text
├── gpu-bridge/  # Rust Vulkan image slots, hardware H.264 encoding and Unix socket for CARLA and Fleet
├── ui/      # @moq-demos/ui — EmbedElement base, Midnight Tide theme, DOM/formatting/sparkline/Vite/test helpers
└── python/  # Shared Python 3.12 virtualenv, loader wrapper, and rootless systemd user-service installer
```

## GPU bridge

Run `just gpu-bridge-check` for offline checks and `just gpu-bridge-gpu` on
Linux with NVIDIA NVENC or AMD RADV. See [Fleet](../fleet/README.md) for
backend selection and worker startup, and [CARLA](../carla/README.md) for
the v1 appliance build.

## Web UI (`@moq-demos/ui`)

See [`ui/EMBED.md`](ui/EMBED.md) for the custom-element embed contract, shared CSS tokens, connection lending, and how to add a new embeddable demo.

Checks:

```bash
bun run --cwd shared/ui check
bun run --cwd shared/ui test
```

## Python helpers (`shared/python/`)

- `venv.sh <demo-dir>` — creates/refreshes a Python 3.12 `.venv` with `uv` and installs the demo package editable (with published `moq-rs` from PyPI).
- `python.sh <demo-dir> <name> ...` — runs the demo's `.venv/bin/python` with `LD_LIBRARY_PATH` (on Linux/Nix) and `SSL_CERT_FILE` configured for manylinux wheels.
- `systemd/install-user-service.sh` — templates and installs rootless systemd user units and prints the `*.env` setup path.
