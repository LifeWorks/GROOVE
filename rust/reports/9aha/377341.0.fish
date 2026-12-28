begin
    set -l queue capybara
    set -l revision (git rev-parse HEAD)
    mkdir -p target/pbs-logs
    qsub -o target/pbs-logs/ -q $queue -v "REVISION=$revision" rust/pbs/mpi_examples.pbs
end
