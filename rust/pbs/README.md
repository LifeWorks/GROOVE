# PBS job output

Submit scripts from the repository root. Read the job's combined output in
`target/pbs/<PBS_JOBID>/job.log`, including the server suffix in the ID.
OpenPBS reads directives at submission time, so previously submitted jobs
can still leave files in the submission directory.

For new jobs, copy the following header and logging setup. Adjust the job
name and resource requests as needed. Keep all PBS directives above the
first shell command.

```bash
#!/bin/bash
#PBS -N nerdss-example
#PBS -l select=1:ncpus=1:mem=2gb
#PBS -l walltime=00:05:00
#PBS -j oe
#PBS -R oe
set -euo pipefail
cd "${PBS_O_WORKDIR:?}"
run="$PWD/target/pbs/${PBS_JOBID:?}"
mkdir -p "$run/tmp"
exec >"$run/job.log" 2>&1
trap 'echo "exit=$?"' EXIT
export TMPDIR="$run/tmp"
```

`-R oe` requests removal of the scheduler's stdout and stderr files at
completion. The script opens its own log before doing any work. If setup
fails before the redirect, check the PBS job history for diagnostics.

Run `bash rust/pbs/check_output.sh` before submitting a new script. CI runs
the same syntax and output checks on all `.pbs` files under this directory.

## Ordered input changes

With `rust/pbs/run.pbs`, use `ADD` for one file or `ADD_LIST` for a
text file containing one path per line in chronological order. Keep
the files available until PBS finishes. Resolve relative paths from
the repository root. `CPP_STAGE` selects the actual rigid-body writer
for a serial import with repeated reaction tables. See the
[rate-change example](../TESTING.md#rigid-body-rate-changes).
