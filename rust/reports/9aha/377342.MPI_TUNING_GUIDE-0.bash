#!/bin/bash
#PBS -N groove-domains
#PBS -l select=2:ncpus=4:mpiprocs=4:mem=8gb
#PBS -l place=scatter
#PBS -l walltime=00:30:00
#PBS -j oe
#PBS -o target/pbs-logs/
#PBS -R oe
set -euo pipefail
cd "${PBS_O_WORKDIR:?}"
out="$PWD/target/pbs/${PBS_JOBID:?}"
mkdir -p "$out"
exec >"$out/job.log" 2>&1
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$out/build"
export RAYON_NUM_THREADS="${WORKERS:-1}"
source rust/mpi/openmpi.sh
case "$RAYON_NUM_THREADS" in
    1) runner=groove-mpi ;;
    2|4) runner=groove-hybrid ;;
    *) exit 2 ;;
esac
ppn=$((4 / RAYON_NUM_THREADS))
ranks=$((2 * ppn))
cargo build --locked --offline --release -j4 --manifest-path rust/rsmpi/Cargo.toml --features hybrid --bin "$runner"
exe="$CARGO_TARGET_DIR/release/$runner"
echo "rsmpi $GROOVE_OMPI_VERSION $runner"
groove_mpi_link "$exe"
case "${PML:-ob1}" in
    ob1) net=(--mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM,tcp") ;;
    ucx) net=(--mca pml ucx --mca pml_ucx_tls any --mca pml_ucx_devices any) ;;
    *) exit 2 ;;
esac
model=${MODEL:-rust/tests/fixtures/pair/distributed.inp}
mpiexec -n "$ranks" --map-by "ppr:$ppn:node:PE=$RAYON_NUM_THREADS" \
    --bind-to core --report-bindings -x RAYON_NUM_THREADS "${net[@]}" \
    "$exe" --distributed "${ranks}x1x1" --profile-exchange \
    -f "$model" -s 123 --out "$out/domains"
