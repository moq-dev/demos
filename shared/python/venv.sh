#!/usr/bin/env bash
# Create or refresh a demo worker's virtualenv.
set -euo pipefail

usage() {
    echo "Usage: venv.sh <demo-dir> [--python <version>] [--extra <name> | --extras <name,...>]..." >&2
    exit 2
}

[[ $# -ge 1 && -n "$1" && "$1" != -* ]] || usage
demo="$(cd -- "$1" && pwd)"
shift
python=3.12
extras=
extra='[A-Za-z0-9]([A-Za-z0-9._-]*[A-Za-z0-9])?'
while (( $# )); do
    (( $# >= 2 )) || usage
    case "$1" in
        --python)
            [[ "$2" =~ ^[0-9]+(\.[0-9]+){1,2}$ ]] || usage
            python="$2"
            ;;
        --extra|--extras)
            [[ "$1" == --extras || "$2" != *,* ]] || usage
            [[ "$2" =~ ^$extra(,$extra)*$ ]] || usage
            extras="${extras:+$extras,}$2"
            ;;
        *) usage ;;
    esac
    shift 2
done

project="$demo/pyproject.toml"
if [[ ! -f "$project" ]]; then
    echo "venv.sh: missing $project" >&2
    exit 1
fi
venv="$demo/.venv"
stamp="$venv/.moq-venv.stamp"

# The devshell exports a PYTHONPATH into its own Python's site-packages. A venv
# does not override it, so a 3.12 interpreter would import packages built for
# another version and fail somewhere unrelated. python.sh does the same.
export PYTHONPATH=

# Invalidate the previous install before either uv command can change it.
# Hash the input up front so edits during installation invalidate it too.
digest="$(sha256sum <"$project")"
rm -f "$stamp"
UV_PYTHON_PREFERENCE=managed uv venv --allow-existing --python "$python" "$venv"

# uv takes extras on the editable requirement itself.
uv pip install --python "$venv/bin/python" --quiet -e "$demo${extras:+[$extras]}"

tmp="$(mktemp "$stamp.XXXXXXXX")"
trap 'rm -f "$tmp"' EXIT
printf '%s\n' "$digest" >"$tmp"
mv -f -- "$tmp" "$stamp"
echo "venv: ready at $venv" >&2
