# PBS job output

Submit scripts in `rust/pbs/` from the repository root. For a prebuilt
installation, use [the standalone package example](../../docs/kodiak.md)
from a study directory. Both routes use the same output layout.

1. [Check current resources](../TESTING.md#queue-selection) and set `Q`
   to an eligible queue.
2. Run `mkdir -p target/pbs-logs` in the submission directory. Keep the
   directory in place until every job finishes.
3. Include `-q "$Q" -o target/pbs-logs/` before the script name, including
   for historical scripts that omit the output directive.

| Location | What to inspect |
|---|---|
| `target/pbs/<PBS_JOBID>/job.log` | Program output and final exit status. Include the server suffix in the ID. |
| `target/pbs/<PBS_JOBID>/` | Files written by the job, including any simulation results |
| `target/pbs-logs/` | Scheduler output retained after setup errors or nonzero exits |

OpenPBS reads directives at submission time. Changes affect future
submissions only. See [the source checkout example](../README.md#pbs-on-this-cluster)
for a bounded run with `rust/pbs/run.pbs`.

For a study spanning multiple jobs, follow the [segment example](../../docs/studies.md#submit-separate-pbs-jobs).
It keeps each job's log here and places persistent inputs, attempt history
and outputs in the study directory. The [developer checks](../TESTING.md#study-driver-and-command-checks)
are separate from researcher submissions.

## Write a job script

For new jobs, copy the following header and logging setup. Adjust the job
name and resource requests as needed. Keep all PBS directives above the
first shell command.

```bash
#!/bin/bash
#PBS -N groove-example
#PBS -l select=1:ncpus=1:mem=2gb
#PBS -l walltime=00:05:00
#PBS -j oe
#PBS -o target/pbs-logs/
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
