#!/bin/bash
# A comparison can combine the stock solver (8159fc9) with a later patch.
# Keep explicit historical inputs, even when a newer reference exists.
groove_cpp_revision() {
    local repo=${PBS_O_WORKDIR:-$PWD} requested
    local final=0b2fe8e9f0bf6c094efadc820ae33c0540df8092
    requested=$(git -C "$repo" rev-parse --verify "${1:-HEAD}^{commit}") || return 1
    if git -C "$repo" cat-file -e "$requested:EXEs/nerdss.cpp" 2>/dev/null; then
        printf '%s\n' "$requested"
    elif git -C "$repo" cat-file -e "$requested:rust/pbs/legacy_source.sh" 2>/dev/null &&
         git -C "$repo" cat-file -e "$final:EXEs/nerdss.cpp" 2>/dev/null; then
        printf '%s\n' "$final"
    else
        echo "C++ reference unavailable for $requested. Fetch legacy-cpp-final with its history before submitting." >&2
        return 1
    fi
}

groove_extract_cpp() {
    local dest=${1:?destination required} revision
    revision=$(groove_cpp_revision "${2:?revision required}") || return 1
    shift 2
    if (( $# == 0 )); then
        set -- EXEs include src Makefile
    fi
    printf 'C++ source %s (%s)\n' "$revision" "$*" >&2
    mkdir -p "$dest" || return 1
    # Touch overlays on extraction so make rebuilds objects copied from earlier jobs.
    (set -o pipefail
     git -C "${PBS_O_WORKDIR:-$PWD}" archive "$revision" -- "$@" | tar -mxf - -C "$dest")
}
