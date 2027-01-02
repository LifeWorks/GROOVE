# Reproduce a study

When [reviewing saved columns](experiment-review.md), archive the study and the complete export separately. Record the original plan ID, planned and post hoc names, time selector and reader build. Use `sources.csv` to trace a retained row through its parent chain. A shared restart endpoint contributes once.

For [multiple conditions](experiments.md), retain the frozen plan and complete task tree, including failed attempts. A [review export](experiments.md#review-bundle) is sufficient to inspect the selected results or replay one task from the start. Keep the original run to continue a checkpoint.

[Save a complete project and verify an upgrade](compatibility-policy.md#back-up-and-restore-a-study)

[Batch example](examples/batch.pbs) · [Python](python-api.md#launch-a-simulation)
· [MPI and PBS](kodiak.md) · [Study driver](studies.md)

For a local graphical workflow, use [seed policies and run records](studio-simulation.md)
and [native continuation](studio-restart.md). Keep exported `provenance.json`
beside each figure. Replaying a recorded stream is a comparison with an
existing experiment, never an additional independent observation.

## Choose a run identity

Save the exact model, molecule files, optional coordinates, command,
runner version, source revision or package digest, seed, environment
settings that affect results, output schedule and checkpoint lineage.
For a parallel run also save the MPI runtime, execution mode, ranks,
workers and any spatial layout. Keep the same input profile on restart.
The simulation engine and its random number generator are unchanged.

A fresh direct run defaults to seed 1. A new GROOVE batch uses each
numerical index as the default seed. With `--seed S` the first requested
index gets S and later entries receive successive integers in request
order. With `--seeds` provide one integer per requested index. A seed of
0 has the same effective stream as 4357. Duplicates within one invocation
are rejected. Reusing indices or explicit seeds across separate batches
can intentionally repeat the same streams. Distinct streams can give
identical short count traces. Preserve the records and checkpoints.

For [migrated projects](migration-tool.md), save the unmodified script,
the report and the destination copy. Compare observations and timestamps
before adopting a new launcher. An import change cannot recover the
effective seed of a previous run. The [Studio window](studio.md)
records an explicit or freshly selected seed for each new launch.

## Test a continuation

Start from a fresh [replay directory](../rust/tests/fixtures/sites/replay/)
in a compute allocation with two cores. These commands work in Bash and
Fish. The first two files capture one JSON result per launch.

```bash
groove batch start model.inp -c coords.txt --out split --indices 1,2 --seeds 123,124 --until 2 --jobs 2 > first.json
groove batch resume split --name finish --indices 1,2 --jobs 2 > finish.json
groove batch status split > records.json
groove run model.inp -c coords.txt -s 123 --out uninterrupted
cmp split/1/finish/DATA/restart.rsdat uninterrupted/restart.rsdat
groove export join counts split/1/DATA/copy_numbers_time.dat split/1/finish/DATA/copy_numbers_time.dat > joined.csv
cmp joined.csv uninterrupted/copy_numbers_time.dat
```

Both comparisons should be silent and exit zero. A native continuation
uses the saved stream. Leave out seed, input and coordinate flags.
Keep `restart.dat` and `rng_state` paired when importing historical
state. See [archive support](../rust/SERIAL_EXCHANGE.md) and the
[distributed checkpoint rules](../rust/mpi/README.md).

## Inspect a failure

Each index has a staged input, `run.json`, `output.log` and an output
directory. Each continuation gets a new child directory. Save the
request and status even when a process failed. The journal includes
requested and effective seeds for fresh launches, the initial seed for
native continuations, recorded commands, status and PBS job ID when
available. It records override names. Save the scientific environment
values separately. Reuse a completed checkpoint, select an unused
destination and leave failed attempts intact.

For separate PBS jobs use [the batch template](examples/batch.pbs).
Supply `ACTION=start`, absolute `MODEL`, optional `COORDS` and
`FIRST_SEED`, `UNTIL` and `GROOVE_PROGRAM`. After both indices finish,
use `ACTION=resume`, the original absolute `REPLICAS`, a new `SEGMENT`
and a later `UNTIL`. The template uses two CPU slots. Its logs remain
under `target/pbs/$PBS_JOBID`. The [two actual submissions](../rust/reports/io05/segments/)
and their results show the continuation parameters. A batch runs local
processes. The [study workflow](studies.md) also manages PBS submissions,
archives, immutable inputs and runner changes.

For independent statistics use [the ensemble reader](analysis.md).
Preserve the original rank and segment boundaries with the raw data.
Deterministic jobs support exact comparisons. Distributed jobs retain
their own streams and use the [existing physical and statistical criteria](../rust/FINAL_ACCEPTANCE_REPORT.md).
