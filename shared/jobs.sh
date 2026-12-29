#!/usr/bin/env bash
# Source from a script with pipefail enabled. Drain even after an error so
# callers can safely clean up outputs once finish_jobs returns.
JOBS=${JOBS:-5}
if ! [[ $JOBS =~ ^[1-9][0-9]*$ ]]; then
    echo "JOBS must be a positive integer" >&2
    exit 2
fi
running=0
failed=0

wait_job() {
    wait -n || failed=1
    running=$((running - 1))
}

run_job() {
    local label=$1
    shift
    if ((running >= JOBS)); then wait_job; fi
    (
        # Bash backgrounds jobs with SIGINT ignored. Restore Ctrl-C for
        # the entire pipeline, including any nested pools.
        trap - INT
        if ! "$@" 2>&1 | awk -v label="$label" '{ print "[" label "] " $0; fflush() }'; then
            echo "[$label] failed" >&2
            exit 1
        fi
    ) &
    running=$((running + 1))
}

finish_jobs() {
    while ((running)); do wait_job; done
    return "$failed"
}
