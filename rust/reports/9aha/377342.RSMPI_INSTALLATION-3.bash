mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ \
  -v "REVISION=$revision,SOURCE_JOB=$source_job,BACKEND=ompi5" rust/pbs/rsmpi_deploy.pbs
