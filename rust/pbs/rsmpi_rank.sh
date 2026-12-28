#!/bin/bash
# Use the same local CPU order for both MPI implementations.
set -euo pipefail
rank=${GROOVE_LOCAL_RANK:-${OMPI_COMM_WORLD_RANK:-${PMI_RANK:?}}}
threads=$1
ppn=$2
logs=$3
shift 3
exec >"$logs/$rank.out" 2>"$logs/$rank.err"
export RAYON_NUM_THREADS="$threads" NERDSS_MPI_CONTACTS=1 NERDSS_MPI_PROFILE=1
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
while read -r key value; do
    if [[ $key == Cpus_allowed_list: ]]; then
        IFS=, read -ra ranges <<<"$value"
        break
    fi
done </proc/self/status
available=()
for part in "${ranges[@]}"; do
    for ((cpu=${part%-*}; cpu<=${part#*-}; cpu++)); do available+=("$cpu"); done
done
first=$(((rank % ppn) * threads))
cpus=("${available[@]:first:threads}")
((${#cpus[@]} == threads))
mask=$(IFS=,;echo "${cpus[*]}")
# MPI launchers may forward HOSTNAME from the leading host. Read the
# kernel name here and retain the inherited value for comparison (#580).
read -r physical </proc/sys/kernel/hostname
if [[ -n ${GROOVE_MPI_MATRIX:-} && $((rank % ppn)) == 0 && ! -f $PWD/cpu-$physical.txt ]]; then
    grep -m1 '^model name' /proc/cpuinfo >"$PWD/cpu-$physical.txt"
fi
echo "$rank $physical $mask ${HOSTNAME:-unset}" >"$logs/$rank.place"
exec taskset -c "$mask" "$@"
