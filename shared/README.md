# Shared packages & scripts

Code shared across multiple demos in this repository.

```text
├── ui/      # @moq-demos/ui — EmbedElement base, Midnight Tide theme, DOM/formatting/sparkline/Vite/test helpers
└── python/  # Shared Python virtualenv, loader wrapper, and rootless systemd user-service installer
```

## Web UI (`@moq-demos/ui`)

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
