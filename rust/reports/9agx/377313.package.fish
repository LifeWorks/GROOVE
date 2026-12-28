begin
    set -l prefix /usr/local/openmpi/5.0.8
    set -lx PATH $prefix/bin $PATH
    set -lx LD_LIBRARY_PATH $prefix/lib $LD_LIBRARY_PATH
    set -lx GROOVE_MPI_PREFIX $prefix
    set -q PBS_JOBID; or exit 2
    set -l run "$PWD/target/pbs/$PBS_JOBID"
    mkdir -p "$run"
    bash check-mpi.sh
    and mpiexec -n 2 bin/nerdss-rs-mpi -f example/short.inp -c example/contact.txt -s 123 --local-contacts --out "$run/fish"
end
