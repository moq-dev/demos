#!/usr/bin/env bash
# Source from a script with pipefail enabled. Drain even after an error so
# callers can safely clean up outputs once finish_jobs returns.
#
# Leaf commands acquire a slot from a single shared FIFO semaphore exported via
# DEMOS_JOB_POOL. Group commands (recipes/scripts that dispatch their own jobs)
# must use run_group so they hold zero slots while children run, preventing
# deadlocks even at JOBS=1.

_moq_default_jobs() {
    local cpus=4
    if command -v nproc >/dev/null 2>&1; then
        cpus=$(nproc)
    elif command -v getconf >/dev/null 2>&1; then
        cpus=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)
    elif command -v sysctl >/dev/null 2>&1; then
        cpus=$(sysctl -n hw.ncpu 2>/dev/null || echo 4)
    fi
    if ! [[ $cpus =~ ^[1-9][0-9]*$ ]]; then
        cpus=4
    fi
    if ((cpus > 12)); then
        echo 12
    else
        echo "$cpus"
    fi
}

JOBS=${JOBS:-$(_moq_default_jobs)}
if ! [[ $JOBS =~ ^[1-9][0-9]*$ ]]; then
    echo "JOBS must be a positive integer" >&2
    exit 2
fi

running=0
failed=0
_MOQ_POOL_OWNER=0
_MOQ_POOL_DIR=
_MOQ_POOL_FD=
_MOQ_PREV_EXIT_TRAP=

_moq_pool_cleanup() {
    local status=$?
    if [[ -n ${_MOQ_POOL_FD:-} ]]; then
        { exec {_MOQ_POOL_FD}>&-; } 2>/dev/null || true
        _MOQ_POOL_FD=
    fi
    if ((_MOQ_POOL_OWNER == 1)) && [[ -n ${_MOQ_POOL_DIR:-} ]]; then
        rm -rf "$_MOQ_POOL_DIR"
        _MOQ_POOL_DIR=
        unset DEMOS_JOB_POOL
        _MOQ_POOL_OWNER=0
    fi
    return "$status"
}

_moq_on_exit() {
    local status=$?
    _moq_pool_cleanup
    if [[ -n ${_MOQ_PREV_EXIT_TRAP:-} ]]; then
        eval "$_MOQ_PREV_EXIT_TRAP"
    fi
    return "$status"
}

if [[ -n ${DEMOS_JOB_POOL:-} && -p ${DEMOS_JOB_POOL:-} ]]; then
    exec {_MOQ_POOL_FD}<>"$DEMOS_JOB_POOL"
else
    _MOQ_POOL_OWNER=1
    _MOQ_POOL_DIR=$(mktemp -d "${TMPDIR:-/tmp}/demos-jobs.XXXXXX")
    DEMOS_JOB_POOL="$_MOQ_POOL_DIR/pool.fifo"
    mkfifo "$DEMOS_JOB_POOL"
    export DEMOS_JOB_POOL
    exec {_MOQ_POOL_FD}<>"$DEMOS_JOB_POOL"
    _moq_i=0
    while ((_moq_i < JOBS)); do
        printf '.' >&"$_MOQ_POOL_FD"
        _moq_i=$((_moq_i + 1))
    done
    unset _moq_i
    _moq_existing_trap=$(trap -p EXIT || true)
    if [[ -n $_moq_existing_trap ]]; then
        # Extract the command string from: trap -- 'cmd' EXIT
        _moq_existing_trap=${_moq_existing_trap#trap -- }
        _moq_existing_trap=${_moq_existing_trap% EXIT}
        eval "_MOQ_PREV_EXIT_TRAP=$_moq_existing_trap"
    fi
    unset _moq_existing_trap
    trap _moq_on_exit EXIT
fi

wait_job() {
    wait -n || failed=1
    running=$((running - 1))
}

run_job() {
    local label=$1
    shift
    if [[ -n ${DEMOS_JOB_IN_SLOT:-} ]]; then
        echo "shared/jobs.sh: nested run_job '$label' inside leaf '$DEMOS_JOB_IN_SLOT' would deadlock at JOBS=1; use run_group for the parent" >&2
        failed=1
        return 2
    fi
    local _tok
    IFS= read -r -n 1 -u "$_MOQ_POOL_FD" _tok
    (
        # Bash backgrounds jobs with SIGINT ignored. Restore Ctrl-C for
        # the entire pipeline, including any nested pools.
        trap - INT
        set -o pipefail
        _moq_released=0
        # shellcheck disable=SC2329 # Invoked via trap EXIT below.
        _moq_release_once() {
            if ((_moq_released == 0)); then
                _moq_released=1
                printf '.' 1>&"$_MOQ_POOL_FD" 2>/dev/null || true
            fi
        }
        trap _moq_release_once EXIT
        if ! (
            exec {_MOQ_POOL_FD}>&-
            export DEMOS_JOB_IN_SLOT="$label"
            "$@"
        ) 2>&1 | (
            exec {_MOQ_POOL_FD}>&-
            exec awk -v label="$label" '{ print "[" label "] " $0; fflush() }'
        ); then
            echo "[$label] failed" >&2
            exit 1
        fi
    ) &
    running=$((running + 1))
}

run_group() {
    local label=$1
    shift
    (
        trap - INT
        set -o pipefail
        if ! (
            exec {_MOQ_POOL_FD}>&-
            "$@"
        ) 2>&1 | (
            exec {_MOQ_POOL_FD}>&-
            exec awk -v label="$label" '{ print "[" label "] " $0; fflush() }'
        ); then
            echo "[$label] failed" >&2
            exit 1
        fi
    ) &
    running=$((running + 1))
}

wait_all_jobs() {
    while ((running)); do wait_job; done
    return "$failed"
}

finish_jobs() {
    while ((running)); do wait_job; done
    _moq_pool_cleanup
    return "$failed"
}
