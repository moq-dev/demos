#!/usr/bin/env bash
# Exercise the real hook and ci recipe with a scratch history and stubbed tools.
set -euo pipefail
hook=$PWD/.githooks/pre-push
real_just=$(command -v just)
mkdir -p .tmp
tmp=$(mktemp -d "$PWD/.tmp/pre-push.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/repo"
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

export IN_NIX_SHELL=impure PATH="$tmp/bin:$PATH"
for tool in quest just nix cargo bun; do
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
touch README.md docs/example.txt quest/plan
git add .
git commit -qm docs
docs=$(git rev-parse HEAD)
expect 'quest check' "a $docs b $base"
expect 'quest check' "a $docs b $zero"
expect '' "(delete) $zero b $docs"

for pkg in shared/ui boy/web fleet/web stage/web voice; do
    mkdir -p "$pkg"
    touch "$pkg/README.md"
    git add "$pkg/README.md"
    git commit -qm "package readme"
    expect 'just ci' "a $(git rev-parse HEAD) b $(git rev-parse HEAD^)"
done
mkdir -p fleet/sim
touch fleet/sim/ASSETS.md
git add fleet/sim/ASSETS.md
git commit -qm "fleet simulator assets"
expect 'just ci' "a $(git rev-parse HEAD) b $(git rev-parse HEAD^)"

echo code > code
git add code
git commit -qm code
tip=$(git rev-parse HEAD)
push="a $tip b $base"
expect 'just ci' "$push"
IN_NIX_SHELL='' expect 'nix develop --command just ci' "$push"
expect 'just ci' "a $tip b ${zero//0/f}" 2>/dev/null

stamp=.git/ci-passed-head
if CHANGE=fail "$real_just" ci >/dev/null 2>&1; then exit 1; fi
[[ ! -e $stamp ]]
CHANGE=dirty "$real_just" ci >/dev/null
[[ ! -e $stamp ]]
CHANGE=clean "$real_just" ci >/dev/null
[[ ! -e $stamp ]]
"$real_just" ci >/dev/null
[[ $(cat "$stamp") == "$tip" ]]
expect '' "$push"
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
echo "pre-push.test.sh: ok"
