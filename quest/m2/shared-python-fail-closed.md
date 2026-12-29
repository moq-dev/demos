# [S] Make shared/python venv, runner, and systemd helpers fail-closed for multi-demo reuse

## Goal

Harden `shared/python/venv.sh`, `shared/python/python.sh`, and `shared/python/systemd/install-user-service.sh` so partial or stale virtualenvs, malformed CLI arguments, unsafe systemd paths/prefixes, and unexpanded `@...@` unit placeholders all fail closed before running or installing—preparing `shared/python/` for clean multi-demo reuse (CARLA today, `stage/mujoco` next) without forking scripts.

## Plan

Decided 2026-12-29 (afk, `/quest-afk`):
- ✅ Add a `pyproject.toml`-hashed `.moq-venv.stamp` written atomically after `uv pip install` succeeds and verified in `python.sh`, parameterize Python version/extras in `venv.sh`, and harden `install-user-service.sh` to validate `prefix`/unit names/space-free `env_dir` and reject any unexpanded `@[A-Z0-9_]+@` placeholders before atomic install (rejected: leaving `python.sh` checking only `-x .venv/bin/python`, which silently runs half-installed or stale venvs; leaving placeholder validation only in `install-user-service.test.sh`; duplicating CARLA-specific Python version and token-scope prose into `stage/mujoco`). Why: `stage/mujoco` (`quest/m3/stage/mujoco.md`) is about to become the second consumer of `shared/python/`, and these checks make broken venvs and malformed systemd units impossible to run or install silently.

Implementation guidance:
- **Fail-closed virtualenv setup & runner (`shared/python/venv.sh`, `shared/python/python.sh`):**
  - Validate CLI arity/usage in both scripts up front (failing with a clear usage line instead of `unbound variable` under `set -u`), and verify `$demo/pyproject.toml` exists in `venv.sh` BEFORE creating `.venv/`.
  - Support optional flags in `venv.sh` (`--python <ver>`, defaulting to `3.12` for backwards compatibility with `carla/sim/venv.sh`, and repeatable `--extra <name>` / `--extras <list>` so `stage/mujoco` can install optional `[video]` without forking `venv.sh`).
  - Remove any existing `$venv/.moq-venv.stamp` before running `uv pip install`, and write a new stamp (e.g. `sha256` of `pyproject.toml` + python version + extras) atomically via temp file + `mv` ONLY after `uv pip install` exits 0.
  - In `python.sh`, verify BOTH `-x "$venv/bin/python"` AND that `$venv/.moq-venv.stamp` exists and matches the current `$demo/pyproject.toml` hash (failing closed with an actionable `"python.sh: venv is missing, incomplete, or out of date with pyproject.toml; run 'just $name venv'."` message instead of running half-installed or stale dependencies). Keep an escape hatch (e.g. only if needed for offline unit tests—prefer having `python.test.sh` exercise the real stamp creation and staleness refusal!).
  - In `python.sh`'s TLS CA fallback (`python.sh:46`), also honor `NIX_SSL_CERT_FILE` before falling back to `/etc/ssl/certs/ca-bundle.crt` and `/etc/ssl/certs/ca-certificates.crt`.
- **Fail-closed systemd user-service installer (`shared/python/systemd/install-user-service.sh`):**
  - Validate arity (`$# >= 3`, at least one unit name), `prefix` matching `^[A-Z][A-Z0-9_]*$` (preventing broken indirect `${!units_var}` expansion and mismatched `@PREFIX_REPO@` substitutions), and each unit name matching `^[A-Za-z0-9._@-]+\.service$` with existing `$demo/systemd/$unit` (blocking empty installs and path traversal via `/` or `..`).
  - Tighten `env_dir` validation (`install-user-service.sh:17`) to disallow spaces (`^/[A-Za-z0-9._/@+-]+$`, matching `repo` and `nix_bin`) because unit templates emit unquoted `EnvironmentFile=@ENV_FILE@`, which systemd splits on whitespace.
  - Render all units into a `mktemp -d` staging directory (cleaned up via `trap`), fail closed **before modifying `$unit_dir` or calling `systemctl`** if ANY rendered unit still contains an unexpanded `@[A-Z0-9_]+@` placeholder, then `chmod 0600` and atomically move staged units into `$unit_dir`.
  - Move the CARLA-specific token-scope prose (`publish $name and subscribe viewer/$name`) out of the shared installer into `carla/sim/systemd/install-user-service.sh`'s stdin heredoc so non-teleop demos print accurate instructions.
- **Tests:**
  - Expand `shared/python/python.test.sh` (verify incomplete venv without stamp is refused, edited `pyproject.toml` invalidates stamp and is refused until `venv.sh` re-runs, `--python`/`--extra` flags pass through, missing args fail with usage) and `shared/python/systemd/install-user-service.test.sh` (verify unexpanded `@UNKNOWN@` placeholder fails without writing `$unit_dir` or calling `systemctl`, spaces in `*_CONFIG_DIR` fail, lowercase/invalid `prefix`, zero units, and `../evil.service` path traversal fail).
  - Run `just carla-sim-check` (`shellcheck -x`, `python.test.sh`, `install-user-service.test.sh`) and `just ci`.

## Related

- [Build MuJoCo headless robotics stage producer in Python](/quest/m3/stage/mujoco.md) - next Python worker reusing `shared/python/` launcher and venv conventions
