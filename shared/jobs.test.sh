#!/usr/bin/env bash
# Exercise shared/jobs.sh: failing leaf propagation with readable output, JOBS=1
# nested groups without deadlock, global concurrency bound across nested groups,
# fail-closed nested leaf guard, and invalid JOBS validation.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
jobs_sh="$here/jobs.sh"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/jobs-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# Clear any enclosing job pool so every subtest exercises a fresh root pool.
unset DEMOS_JOB_POOL DEMOS_JOB_IN_SLOT JOBS

# 1. Invalid JOBS is rejected with exit 2.
for bad in 0 -1 abc ""; do
    if [[ -z $bad ]]; then
        continue
    fi
    status=0
    JOBS="$bad" bash -euo pipefail -c 'source "$1"' _ "$jobs_sh" 2>/dev/null || status=$?
    if ((status != 2)); then
        echo "expected exit 2 for JOBS=$bad, got $status" >&2
        exit 1
    fi
done

# 2. A failing leaf fails the whole command and preserves readable labeled output.
cat >"$tmp/leaf_fail.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
source "$1"
run_job ok echo "leaf ok output"
run_job broken bash -c 'echo "diagnostic stdout line"; echo "diagnostic stderr line" >&2; exit 7'
finish_jobs
SH
chmod +x "$tmp/leaf_fail.sh"

out=$tmp/fail.out
err=$tmp/fail.err
if JOBS=2 bash "$tmp/leaf_fail.sh" "$jobs_sh" >"$out" 2>"$err"; then
    echo "expected failing leaf to fail finish_jobs" >&2
    exit 1
fi
grep -Fq '[ok] leaf ok output' "$out" || { echo "missing ok output: $(cat "$out")" >&2; exit 1; }
grep -Fq '[broken] diagnostic stdout line' "$out" || { echo "missing stdout diagnostic: $(cat "$out")" >&2; exit 1; }
grep -Fq '[broken] diagnostic stderr line' "$out" || { echo "missing stderr diagnostic: $(cat "$out")" >&2; exit 1; }
grep -Fq '[broken] failed' "$err" || { echo "missing failed marker on stderr: $(cat "$err")" >&2; exit 1; }

# 3. A failing leaf inside a nested run_group also fails the root command with readable output.
cat >"$tmp/nested_group_fail.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
source "$1"
run_job sub-ok echo "sub ok"
run_job sub-fail bash -c 'echo "nested leaf boom" >&2; exit 3'
finish_jobs
SH
chmod +x "$tmp/nested_group_fail.sh"

if JOBS=1 bash -euo pipefail -c '
    source "$1"
    run_group child bash "$2" "$1"
    run_job sibling echo "sibling ok"
    finish_jobs
' _ "$jobs_sh" "$tmp/nested_group_fail.sh" >"$out" 2>"$err"; then
    echo "expected nested leaf failure to fail root pool" >&2
    exit 1
fi
grep -Fq '[child] [sub-fail] nested leaf boom' "$out" || { echo "missing nested diagnostic: $(cat "$out")" >&2; exit 1; }
grep -Fq '[child] failed' "$err" || { echo "missing group failed marker: $(cat "$err")" >&2; exit 1; }
grep -Fq '[sibling] sibling ok' "$out" || { echo "sibling did not drain: $(cat "$out")" >&2; exit 1; }

# 4. JOBS=1 with nested run_group -> run_group -> run_job completes without deadlocking,
#    and the shared FIFO enforces the global concurrency bound across sibling groups.
cat >"$tmp/worker.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
lockdir=$1
active_dir=$2
max_file=$3
id=$4
# Atomically update active count and record high-water mark using mkdir lock.
enter() {
    while ! mkdir "$lockdir" 2>/dev/null; do :; done
    touch "$active_dir/$id"
    local count max
    count=$(find "$active_dir" -mindepth 1 -maxdepth 1 | wc -l)
    max=$(cat "$max_file" 2>/dev/null || echo 0)
    if ((count > max)); then
        echo "$count" >"$max_file"
    fi
    rmdir "$lockdir"
}
leave() {
    while ! mkdir "$lockdir" 2>/dev/null; do :; done
    rm -f "$active_dir/$id"
    rmdir "$lockdir"
}
enter
sleep 0.05
leave
echo "done $id"
SH
chmod +x "$tmp/worker.sh"

cat >"$tmp/sub_group.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
source "$1"
prefix=$2
lockdir=$3
active_dir=$4
max_file=$5
worker=$6
for i in 1 2 3; do
    run_job "${prefix}-${i}" bash "$worker" "$lockdir" "$active_dir" "$max_file" "${prefix}-${i}"
done
finish_jobs
SH
chmod +x "$tmp/sub_group.sh"

for cap in 1 2; do
    active="$tmp/active-$cap"
    mkdir -p "$active"
    max_file="$tmp/max-$cap"
    echo 0 >"$max_file"
    JOBS="$cap" bash -euo pipefail -c '
        source "$1"
        run_group g1 bash "$2" "$1" g1 "$3" "$4" "$5" "$6"
        run_group g2 bash "$2" "$1" g2 "$3" "$4" "$5" "$6"
        run_job root-leaf bash "$6" "$3" "$4" "$5" root-leaf
        finish_jobs
    ' _ "$jobs_sh" "$tmp/sub_group.sh" "$tmp/lock-$cap" "$active" "$max_file" "$tmp/worker.sh" >"$out" 2>"$err"
    observed=$(cat "$max_file")
    if ((observed > cap)); then
        echo "concurrency exceeded JOBS=$cap across nested groups (observed $observed)" >&2
        exit 1
    fi
    if ((observed < 1)); then
        echo "no workers recorded for JOBS=$cap" >&2
        exit 1
    fi
done

# 5. Nested run_job inside a run_job leaf fails closed even when JOBS > 1.
if JOBS=4 bash -euo pipefail -c '
    source "$1"
    run_job outer bash -euo pipefail -c "source \"\$1\"; run_job inner echo oops; finish_jobs" _ "$1"
    finish_jobs
' _ "$jobs_sh" >"$out" 2>"$err"; then
    echo "expected nested run_job inside leaf to fail closed" >&2
    exit 1
fi
grep -Fq 'would deadlock at JOBS=1' "$out" || { echo "missing deadlock guard error: $(cat "$out")" >&2; exit 1; }

# 6. Pool temp directory is cleaned up after finish_jobs, and a prior EXIT trap still runs.
trap_marker="$tmp/prior-trap-ran"
JOBS=2 bash -euo pipefail -c '
    trap "touch \"$2\"" EXIT
    source "$1"
    echo "$DEMOS_JOB_POOL" >"$3"
    run_job a echo hi
    finish_jobs
' _ "$jobs_sh" "$trap_marker" "$tmp/pool_path" >"$out"
pool_path=$(cat "$tmp/pool_path")
if [[ -e $(dirname "$pool_path") ]]; then
    echo "pool directory was not cleaned up: $(dirname "$pool_path")" >&2
    exit 1
fi
if [[ ! -f $trap_marker ]]; then
    echo "prior EXIT trap was clobbered by shared/jobs.sh" >&2
    exit 1
fi

# 7. Caller stderr remains intact after finish_jobs (both owner and attached child).
JOBS=2 bash -euo pipefail -c '
    source "$1"
    run_job a echo hi
    finish_jobs
    echo "post-finish stderr visible" >&2
' _ "$jobs_sh" >"$out" 2>"$err"
grep -Fq 'post-finish stderr visible' "$err" || { echo "stderr was lost after finish_jobs: $(cat "$err")" >&2; exit 1; }

# 8. wait_all_jobs barriers a phase without closing the pool for subsequent leaves.
JOBS=1 bash -euo pipefail -c '
    source "$1"
    run_job phase1 echo "phase1"
    wait_all_jobs
    run_job phase2 echo "phase2"
    finish_jobs
' _ "$jobs_sh" >"$out" 2>"$err"
grep -Fq '[phase1] phase1' "$out" || { echo "missing phase1 output" >&2; exit 1; }
grep -Fq '[phase2] phase2' "$out" || { echo "missing phase2 output" >&2; exit 1; }

echo "jobs.test.sh: ok"
