#!/usr/bin/env bash
# Exercise the real hook and ci recipe with a scratch history and stubbed tools.
set -euo pipefail
hook=$PWD/.githooks/pre-push
real_just=$(command -v just)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/pre-push.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/sysbin" "$tmp/repo"
for sys in bash git awk uname dirname grep rm cat touch; do
    if sys_path=$(command -v "$sys" 2>/dev/null); then
        ln -s "$sys_path" "$tmp/sysbin/$sys"
    fi
done
cp justfile "$tmp/repo"
mkdir "$tmp/repo/.githooks" "$tmp/landed"
cp .githooks/docs-only "$tmp/repo/.githooks"
# The shared git hooks run a copy of the landed hook with no docs-only beside it.
cp "$hook" "$tmp/landed/pre-push"
# A hook may inherit the linked worktree's Git environment.
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)
cd "$tmp/repo"
git init -q -b main
git config user.name Test
git config user.email test@example.org
git config commit.gpgSign false
git config core.hooksPath /dev/null
touch flake.nix
git add .
git commit -qm base
base=$(git rev-parse HEAD)
zero=${base//?/0}
git update-ref refs/remotes/origin/main "$base"
git symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/main

export IN_NIX_SHELL=impure DEMOS_DEV_SHELL=1 PATH="$tmp/bin:$PATH"
for tool in quest just nix cargo bun snek ruff pyright shellcheck; do
    cat > "$tmp/bin/$tool" <<'STUB'
#!/usr/bin/env bash
echo "${0##*/} $*"
if [[ $1 == check ]]; then
    case ${CHANGE:-} in
        dirty) touch untracked ;;
        clean) rm untracked ;;
        head) git commit --allow-empty -qm moved ;;
        fail) exit 1 ;;
    esac
fi
STUB
    chmod +x "$tmp/bin/$tool"
done

expect() {
    local actual copy
    for copy in "$hook" "$tmp/landed/pre-push"; do
        actual=$("$copy" origin <<< "$2")
        if [[ $actual != "$1" ]]; then
            echo "$copy for $2: expected '$1', got '$actual'" >&2
            exit 1
        fi
    done
}

mkdir docs quest
touch README.md docs/example.md quest/plan.md
git add .
git commit -qm docs
docs=$(git rev-parse HEAD)
expect 'quest check' "a $docs b $base"
expect 'quest check' "a $docs b $zero"
expect '' "(delete) $zero b $docs"

# Without quest on PATH, docs-only pushes fall back to the flake's quest check instead of exiting 0.
case "$(uname -sm)" in
    "Linux x86_64") expected_system=x86_64-linux ;;
    "Linux aarch64") expected_system=aarch64-linux ;;
    "Darwin arm64") expected_system=aarch64-darwin ;;
    *) expected_system="" ;;
esac
if [[ -n $expected_system ]]; then
    mkdir "$tmp/bin-no-quest"
    for tool in just nix cargo bun snek ruff pyright shellcheck; do
        cp "$tmp/bin/$tool" "$tmp/bin-no-quest/$tool"
    done
    # Use isolated system utilities so host quest/nix binaries never leak onto PATH.
    PATH="$tmp/bin-no-quest:$tmp/sysbin" expect "nix build --accept-flake-config --no-link --print-build-logs .#checks.${expected_system}.quest" "a $docs b $base"
    rm "$tmp/bin-no-quest/nix"
    for copy in "$hook" "$tmp/landed/pre-push"; do
        if PATH="$tmp/bin-no-quest:$tmp/sysbin" "$copy" origin <<< "a $docs b $base" >/dev/null 2>&1; then
            echo "$copy unexpectedly allowed docs-only push without quest or nix" >&2
            exit 1
        fi
    done
fi

for input in docs/example.ts quest/foo.json docs/build.sh quest/task.sh new/embed/README.md fleet/sim/ASSETS.md AGENTS.md sub/CLAUDE.md; do
    mkdir -p "$(dirname "$input")"
    touch "$input"
    git add "$input"
    git commit -qm "$input"
    expect 'just ci' "a $(git rev-parse HEAD) b $(git rev-parse HEAD^)"
done

echo code > code
git add code
git commit -qm code
tip=$(git rev-parse HEAD)
push="a $tip b $base"
expect 'just ci' "$push"
IN_NIX_SHELL='' expect 'nix develop --command just ci' "$push"
DEMOS_DEV_SHELL='' expect 'nix develop --command just ci' "$push"
# Another repo's Nix shell lacking any required dev tool must not bypass nix develop.
for missing in ruff pyright shellcheck snek; do
    mkdir -p "$tmp/bin-no-$missing"
    for tool in quest just nix cargo bun snek ruff pyright shellcheck; do
        [[ $tool == "$missing" ]] && continue
        cp "$tmp/bin/$tool" "$tmp/bin-no-$missing/$tool"
    done
    PATH="$tmp/bin-no-$missing:$tmp/sysbin" expect 'nix develop --command just ci' "$push"
done
expect 'just ci' "a $tip b ${zero//0/f}" 2>/dev/null

stamp=.git/ci-passed-head
if CHANGE=fail "$real_just" ci >/dev/null 2>&1; then exit 1; fi
[[ ! -e $stamp ]]
CHANGE=dirty "$real_just" ci >/dev/null
[[ ! -e $stamp ]]
CHANGE=clean "$real_just" ci >/dev/null
[[ ! -e $stamp ]]
"$real_just" ci >/dev/null
[[ $(cat "$stamp") == "$tip offline" ]]
expect '' "$push"
# Legacy stamps without a mode still satisfy non-embed pushes.
echo "$tip" > "$stamp"
expect '' "$push"
"$real_just" ci >/dev/null
touch untracked
expect 'just ci' "$push"
rm untracked
expect 'just ci' "$push
c $docs d $base"
echo change >> code
expect 'just ci' "$push"
git add code
expect 'just ci' "$push"
git restore --staged --worktree code
# A failed rerun invalidates an earlier success on the very same commit.
if CHANGE=fail "$real_just" ci >/dev/null 2>&1; then exit 1; fi
[[ ! -e $stamp ]]
expect 'just ci' "$push"
CHANGE='head' "$real_just" ci >/dev/null
[[ ! -e $stamp ]]

# A code change and its revert must not disappear behind the final docs diff.
git rm -q code
git commit -qm revert
expect 'just ci' "a $(git rev-parse HEAD) b $base"

# Commits touching rattle/ or snek.toml also verify MIR upload availability, even after a cached just ci.
touch snek.toml
git add snek.toml
git commit -qm snek-pin
snek_pin=$(git rev-parse HEAD)
expect $'just ci\nsnek upload --check' "a $snek_pin b $snek_pin^"
IN_NIX_SHELL='' expect 'nix develop --command bash -euo pipefail -c just ci && snek upload --check' "a $snek_pin b $snek_pin^"
"$real_just" ci >/dev/null
expect 'snek upload --check' "a $snek_pin b $snek_pin^"
IN_NIX_SHELL='' expect 'nix develop --command snek upload --check' "a $snek_pin b $snek_pin^"

mkdir -p rattle/boy_core/mir
echo hash > rattle/boy_core/mir/rpkg.sha256
git add rattle/boy_core/mir/rpkg.sha256
git commit -qm rattle-mir
rattle_mir=$(git rev-parse HEAD)
expect $'just ci\nsnek upload --check' "a $rattle_mir b $snek_pin"
expect $'just ci\nsnek upload --check' "a $rattle_mir b $zero"
"$real_just" ci >/dev/null
expect 'snek upload --check' "a $rattle_mir b $snek_pin"

# Non-rattle commits do not invoke snek upload --check even when snek.toml is present.
echo other > other
git add other
git commit -qm other
other=$(git rev-parse HEAD)
expect 'just ci' "a $other b $rattle_mir"
"$real_just" ci >/dev/null
expect '' "a $other b $rattle_mir"

# Embed-packaging commits require a consumer (or release) stamp, never waving through an offline stamp.
mkdir -p shared/ui/src
echo 'export const x = 1;' > shared/ui/src/embed.ts
git add shared/ui/src/embed.ts
git commit -qm embed
embed_tip=$(git rev-parse HEAD)
expect 'just ci consumer' "a $embed_tip b $other"
IN_NIX_SHELL='' expect 'nix develop --command just ci consumer' "a $embed_tip b $other"
"$real_just" ci >/dev/null
[[ $(cat "$stamp") == "$embed_tip offline" ]]
expect 'just ci consumer' "a $embed_tip b $other"
echo "$embed_tip" > "$stamp"
expect 'just ci consumer' "a $embed_tip b $other"
"$real_just" ci consumer >/dev/null
[[ $(cat "$stamp") == "$embed_tip consumer" ]]
expect '' "a $embed_tip b $other"
"$real_just" ci release >/dev/null
[[ $(cat "$stamp") == "$embed_tip release" ]]
expect '' "a $embed_tip b $other"
git checkout -q "$other"

# Pushing a non-HEAD ref that touches rattle/ or snek.toml is refused so the wrong tree is never checked.
for copy in "$hook" "$tmp/landed/pre-push"; do
    if "$copy" origin <<< "a $rattle_mir b $snek_pin" >/dev/null 2>&1; then
        echo "$copy unexpectedly allowed pushing non-HEAD rattle tip" >&2
        exit 1
    fi
    if "$copy" origin <<< "a $other b $rattle_mir
c $rattle_mir d $snek_pin" >/dev/null 2>&1; then
        echo "$copy unexpectedly allowed multi-ref push with non-HEAD rattle tip" >&2
        exit 1
    fi
done

# Dirty rattle/ or snek.toml files in the working tree are also refused when pushing a rattle commit.
git checkout -q "$rattle_mir"
echo dirty >> rattle/boy_core/mir/rpkg.sha256
for copy in "$hook" "$tmp/landed/pre-push"; do
    if "$copy" origin <<< "a $rattle_mir b $snek_pin" >/dev/null 2>&1; then
        echo "$copy unexpectedly allowed pushing rattle tip with dirty rattle/" >&2
        exit 1
    fi
done
git checkout -q -- rattle/boy_core/mir/rpkg.sha256
touch rattle/boy_core/mir/untracked
for copy in "$hook" "$tmp/landed/pre-push"; do
    if "$copy" origin <<< "a $rattle_mir b $snek_pin" >/dev/null 2>&1; then
        echo "$copy unexpectedly allowed pushing rattle tip with untracked rattle/ file" >&2
        exit 1
    fi
done
rm rattle/boy_core/mir/untracked
echo "pre-push.test.sh: ok"
