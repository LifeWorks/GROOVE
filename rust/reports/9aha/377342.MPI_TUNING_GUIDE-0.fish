mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ -v GROOVE_OPENMPI=5,PML=ucx,WORKERS=2 "$script"
