#!/bin/bash
#PBS -N groove-example
#PBS -l select=2:ncpus=2:mpiprocs=2:mem=6gb
#PBS -l place=scatter
#PBS -l walltime=00:12:00
#PBS -j oe
#PBS -o target/pbs-logs/
#PBS -R oe
set -euo pipefail
cd "${PBS_O_WORKDIR:?}"
run="$PWD/target/pbs/${PBS_JOBID:?}"
mkdir -p "$run"
exec >"$run/job.log" 2>&1
trap 'echo "exit=$?"' EXIT
export PATH="$HOME/.cargo/bin:$PATH"
peer=$(awk -v me="$(hostname -s)" '{split($1,h,"."); if(h[1]!=me){print $1; exit}}' "$PBS_NODEFILE")
address=$(getent ahostsv4 "$peer" | awk 'NR==1{print $1}')
iface=$(ip -o route get "$address" | awk '{for(i=1;i<NF;i++) if($i=="dev"){print $(i+1);exit}}')
export OMPI_MCA_btl_tcp_if_include="${iface:?}"
source rust/mpi/openmpi.sh
export CARGO_TARGET_DIR="$run/build" RAYON_NUM_THREADS=2
cargo build -j2 --locked --offline --release --manifest-path rust/rsmpi/Cargo.toml --features hybrid --bin groove-hybrid
exe="$CARGO_TARGET_DIR/release/groove-hybrid"
echo "rsmpi $GROOVE_OMPI_VERSION groove-hybrid"
groove_mpi_link "$exe"
timeout -k 15s 150s mpiexec -n 2 --map-by ppr:1:node:PE=2 --bind-to core \
  --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM,tcp" -x RAYON_NUM_THREADS \
  "$exe" -f rust/tests/fixtures/rigid/box.inp -s 123 --until 10 --out "$run/hybrid"
