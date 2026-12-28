set -lx RAYON_NUM_THREADS 2
set -l model rust/tests/fixtures/rigid/box.inp
set -l launch mpiexec -n 2
if test "$BACKEND" = mpich
    set launch mpiexec -launcher fork -n 2
else
    set launch mpiexec --host (hostname):4 --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM" -n 2
end
$launch "$GROOVE_RS_PREFIX/bin/nerdss-rs-rsmpi-hybrid" -f "$model" -r "$GROOVE_STUDY/start/restart.rsdat" --until 10 --out "$GROOVE_STUDY/continued"
