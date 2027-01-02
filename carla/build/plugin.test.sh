#!/usr/bin/env bash
# Offline test for include/carla_bridge.h and plugin/MoqBridge: the header is
# valid C11 and C++17 on its own, and the module's real sources compile without
# warnings and pass tests/plugin against mock Unreal headers, a modeled GPU and
# a modeled bridge. Needs Linux and a C and C++ compiler (CC and CXX override cc
# and c++).
# Usage: ./plugin.test.sh [test name substring]
set -euo pipefail
if [ "$(uname -s)" != Linux ]; then
    echo "plugin.test.sh: SKIPPED, needs Linux" >&2
    exit 0
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tests="$here/tests/plugin"
header="$here/../include/carla_bridge.h"
cc=${CC:-cc}
cxx=${CXX:-c++}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# shellcheck source=../../shared/jobs.sh
source "$here/../../shared/jobs.sh"

warnings=(-Wall -Wextra -Werror)
run_job header-c11 "$cc" -fsyntax-only -x c -std=c11 "${warnings[@]}" "$header"
run_job header-cxx17 "$cxx" -fsyntax-only -x c++ -std=c++17 "${warnings[@]}" "$header"

flags=("${warnings[@]}" -g -O1 '-fsanitize=address,undefined' -fno-sanitize-recover=all -DMOQBRIDGE_API=
    -I"$tests" -I"$tests/unreal" -I"$here/../include" -I"$here/plugin/MoqBridge/Public")

# The library the plugin loads, then one missing each entry point in turn,
# which goes by another name there.
run_job bridge "$cc" -std=c11 "${warnings[@]}" -shared -fPIC -I"$here/../include" -o "$tmp/libcarla_bridge.so" "$tests/bridge.c"
symbols=()
for symbol in open import wanted acquire submit cancel fail close; do
    symbols+=("carla_bridge_source_$symbol")
done
for symbol in "${symbols[@]}" carla_bridge_abi_version carla_bridge_error; do
    run_job "$symbol" "$cc" -std=c11 "${warnings[@]}" -shared -fPIC -I"$here/../include" "-D$symbol=missing" \
        -o "$tmp/without_$symbol.so" "$tests/bridge.c"
done

# Unreal 4.26 compiles its modules as C++14.
sources=("$here"/plugin/MoqBridge/Private/*.cpp "$tests/unreal/Core.cpp" "$tests"/*.cpp)
objects=()
for source in "${sources[@]}"; do
    object="$tmp/$(basename "$source").o"
    run_job "${source##*/}" "$cxx" -std=c++14 "${flags[@]}" -c -o "$object" "$source"
    objects+=("$object")
done
if ! wait_all_jobs; then
    finish_jobs
fi
# The library's calls resolve to the model inside the executable.
# Without address randomization: AddressSanitizer in GCC 13, Ubuntu 24.04's,
# crashes at startup when the kernel's places a mapping where its shadow goes.
link_and_test() {
    "$cxx" -fsanitize=address,undefined -rdynamic -o "$tmp/test" "${objects[@]}" -ldl
    setarch -R "$tmp/test" "$tmp" "$@"
}
run_job link-and-test link_and_test "$@"
finish_jobs

echo "plugin.test.sh: ok"
