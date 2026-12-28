(
  set -euo pipefail
  export PATH="$HOME/.cargo/bin:$PATH"
  source rust/mpi/openmpi.sh
  run="$PWD/target/pbs/${PBS_JOBID:?}"
  mkdir -p "$run"
  export CARGO_TARGET_DIR="$run/ompi-$GROOVE_OMPI_VERSION"
  cargo build -j4 --locked --offline --release --manifest-path rust/rsmpi/Cargo.toml --bin groove-mpi
  exe="$CARGO_TARGET_DIR/release/groove-mpi"
  echo "rsmpi $GROOVE_OMPI_VERSION groove-mpi" >"$run/selection.txt"
  groove_mpi_link "$exe"
  model=rust/tests/fixtures/rigid/box.inp
  launch=(mpiexec --host "$(hostname):4" --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM")
  "${launch[@]}" -n 4 "$exe" -f "$model" -s 123 --until 3 --out "$run/start"
  "${launch[@]}" -n 2 "$exe" -f "$model" -r "$run/start/restart.rsdat" --until 10 --out "$run/rest"
)
