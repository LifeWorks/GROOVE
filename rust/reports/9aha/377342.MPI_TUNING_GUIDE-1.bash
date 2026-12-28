mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ "$script"
