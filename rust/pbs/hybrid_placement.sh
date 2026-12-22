#!/bin/bash
# Record the CPU list inherited by the executable inside each MPI rank.
set -euo pipefail
prefix=$1
shift
read -r host </proc/sys/kernel/hostname
while read -r label cpus <&3; do
    if [[ $label == Cpus_allowed_list: ]]; then
        printf '%s\t%s\t%s\t%s\t%s\n' "${OMPI_COMM_WORLD_SIZE:?}" "${OMPI_COMM_WORLD_RANK:?}" \
            "${RAYON_NUM_THREADS:?}" "${host:?}" "${cpus:?}" >"$prefix.$OMPI_COMM_WORLD_RANK"
        exec "$@" 3<&-
    fi
done 3</proc/self/status
exit 1
