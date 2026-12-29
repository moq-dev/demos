#!/usr/bin/env bash
# Exercise the demo entry points in a disposable checkout without fetching wheels.
set -euo pipefail
demo="$1"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
repo="$(cd "$tmp" && pwd -P)"
root="$(cd "$(dirname "$0")/../.." && pwd)"
worker="$repo/${demo#"$root"/}"
mkdir -p "$worker" "$repo/bin"
cp "$demo"/*.sh "$worker/"
mkdir -p "$repo/shared"
cp -R "$(dirname "$0")" "$repo/shared/python"
export PATH="$repo/bin:$PATH" PYTHONPATH=/devshell LD_LIBRARY_PATH=/existing

cat >"$repo/bin/uv" <<'EOF'
#!/usr/bin/env bash
set -eu
test "${PYTHONPATH-unset}" = ""
printf '%s\n' "$*"
if [[ "$1" == venv ]]; then
    mkdir -p "$5/bin"
elif [[ "${FAIL_INSTALL:-}" == 1 ]]; then
    echo "install failed" >&2
    exit 1
fi
EOF
chmod +x "$repo/bin/uv"
venv="$worker/.venv"
shared="$repo/shared/python"

reject() {
    local message="$1"
    shift
    if "$@" >"$tmp/output" 2>"$tmp/error"; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
    grep -Fq "$message" "$tmp/error" || { cat "$tmp/error" >&2; exit 1; }
}

reject "Usage:" "$shared/venv.sh"
reject "Usage:" "$shared/venv.sh" "$worker" --python
reject "Usage:" "$shared/venv.sh" "$worker" --extra --python
reject "Usage:" "$shared/venv.sh" "$worker" --extras video,,audio
reject "Usage:" "$shared/venv.sh" "$worker" --unknown 3.13
reject "Usage:" "$shared/python.sh"
reject "Usage:" "$shared/python.sh" "$worker"
reject "missing $worker/pyproject.toml" "$worker/venv.sh"
test ! -e "$venv"

cp "$demo/pyproject.toml" "$worker/"
"$worker/venv.sh" >"$tmp/build"
grep -Fxq "venv --allow-existing --python 3.12 $venv" "$tmp/build"
grep -Fxq "pip install --python $venv/bin/python --quiet -e $worker" "$tmp/build"

cat >"$venv/bin/python" <<'EOF'
#!/usr/bin/env bash
set -eu
test "$#" = 2 && test "$1" = -m && test "$2" = "two words" || exit 1
printf '%s|%s|%s\n' "$PYTHONPATH" "$LD_LIBRARY_PATH" "${SSL_CERT_FILE:-}"
EOF
cat >"$repo/bin/uname" <<'EOF'
#!/usr/bin/env bash
echo "$OS_NAME"
EOF
cat >"$repo/bin/g++" <<'EOF'
#!/usr/bin/env bash
case "$1" in
-print-file-name=libstdc++.so.6) echo /gcc/lib/libstdc++.so.6 ;;
*) echo "${1#-print-file-name=}" ;;
esac
EOF
chmod +x "$venv/bin/python" "$repo/bin/uname" "$repo/bin/g++"
export OS_NAME=Linux SSL_CERT_FILE=/custom/ca.pem
test "$("$worker/python.sh" -m "two words")" = '|/gcc/lib:/existing|/custom/ca.pem'

# Even an executable interpreter can't authorize a failed or stale install.
reject "install failed" env FAIL_INSTALL=1 "$worker/venv.sh"
test ! -e "$venv/.moq-venv.stamp"
reject "venv is missing, incomplete, or out of date" "$worker/python.sh" -m "two words"
"$worker/venv.sh"
echo '# changed' >>"$worker/pyproject.toml"
reject "venv is missing, incomplete, or out of date" "$worker/python.sh" -m "two words"
"$shared/venv.sh" "$worker" --python 3.13 --extra video --extra audio --extras one,two >"$tmp/build"
grep -Fxq "venv --allow-existing --python 3.13 $venv" "$tmp/build"
grep -Fxq "pip install --python $venv/bin/python --quiet -e ${worker}[video,audio,one,two]" "$tmp/build"
test "$("$worker/python.sh" -m "two words")" = '|/gcc/lib:/existing|/custom/ca.pem'

cat >"$repo/bin/g++" <<'EOF'
#!/usr/bin/env bash
echo "${1#-print-file-name=}"
EOF
if "$worker/python.sh" -m "two words" 2>/dev/null; then
    echo "ran without locating libstdc++ or libz" >&2
    exit 1
fi

export OS_NAME=Darwin
export NIX_SSL_CERT_FILE="$tmp/nix.pem"
touch "$NIX_SSL_CERT_FILE"
test "$("$worker/python.sh" -m "two words")" = '|/existing|/custom/ca.pem'
unset SSL_CERT_FILE
test "$("$worker/python.sh" -m "two words")" = "|/existing|$NIX_SSL_CERT_FILE"
unset NIX_SSL_CERT_FILE
for bundle in /etc/ssl/certs/ca-bundle.crt /etc/ssl/certs/ca-certificates.crt; do
    if [[ -r "$bundle" ]]; then
        test "$("$worker/python.sh" -m "two words")" = "|/existing|$bundle"
        break
    fi
done
