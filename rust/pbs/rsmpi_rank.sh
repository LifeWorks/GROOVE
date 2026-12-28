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
# The physical hostname can differ from the inherited HOSTNAME (#580).
read -r physical </proc/sys/kernel/hostname
read -ra plan <"$PWD/pbs-cpus/${physical%%.*}.slots"
first=$(((rank % ppn) * threads))
cpus=("${plan[@]:first:threads}")
((${#cpus[@]} == threads))
mask=$(IFS=,;echo "${cpus[*]}")
read_affinity() {
    local key value part cpu
    local -a ranges
    available=()
    while read -r key value; do
        if [[ $key == Cpus_allowed_list: ]]; then
            IFS=, read -ra ranges <<<"$value"
            break
        fi
    done </proc/self/status
    for part in "${ranges[@]}"; do
        for ((cpu=${part%-*}; cpu<=${part#*-}; cpu++)); do available+=("$cpu"); done
    done
}
# Use only the subset both PBS and the launcher permit. Check the effective
# binding after taskset, since the kernel may narrow a requested mask (#640).
read_affinity
echo "${available[*]}" >"$logs/$rank.allowed"
for cpu in "${cpus[@]}"; do
    [[ " ${available[*]} " == *" $cpu "* ]] || { echo "Cannot bind $physical to $cpu" >&2; exit 2; }
done
taskset -pc "$mask" "$$" >"$logs/$rank.binding"
read_affinity
[[ ${available[*]} == "${cpus[*]}" ]]
if [[ -n ${GROOVE_MPI_MATRIX:-} && $((rank % ppn)) == 0 && ! -f $PWD/cpu-$physical.txt ]]; then
    grep -m1 '^model name' /proc/cpuinfo >"$PWD/cpu-$physical.txt"
fi
echo "$rank $physical $mask ${HOSTNAME:-unset}" >"$logs/$rank.place"
exec "$@"
