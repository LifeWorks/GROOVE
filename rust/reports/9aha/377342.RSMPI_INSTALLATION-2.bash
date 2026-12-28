export GROOVE_STUDY="$PWD/target/pbs/${PBS_JOBID:?}/portable-$BACKEND"
export GROOVE_RS_PREFIX="$GROOVE_STUDY/install"
export CARGO_TARGET_DIR="$GROOVE_STUDY/build"
mkdir -p "$GROOVE_STUDY"
if [[ $BACKEND == mpich ]]; then
    cargo install --locked --offline -j4 --path rust/rsmpi --features hybrid --bins --root "$GROOVE_RS_PREFIX"
else
    CARGO_BUILD_JOBS=4 bash rust/mpi/install.sh "$GROOVE_RS_PREFIX"
fi
model=rust/tests/fixtures/rigid/box.inp
if [[ $BACKEND == mpich ]]; then
    launch=(mpiexec -launcher fork -n 2)
else
    launch=(mpiexec --host "$(hostname):4" --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM" -n 2)
fi
"${launch[@]}" "$GROOVE_RS_PREFIX/bin/groove-mpi" -f "$model" -s 17 --until 4 --out "$GROOVE_STUDY/start"
