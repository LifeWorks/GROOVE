# Run GROOVE on Kodiak with PBS

For an existing [experiment](experiment-review.md), use [review.pbs](examples/review.pbs).
Submit from a fresh directory containing `target/pbs-logs/`, after selecting
an available queue. In Bash, with `prefix` set to the absolute path of the
installation, `study` to the completed experiment and `guides` to the
installed documentation, use `qsub -q "$queue" -v GROOVE_PREFIX="$prefix",STUDY="$study" "$guides/examples/review.pbs"`.
Keep commas out of PBS variable paths. Look for `review-multi/index.json`
under `target/pbs/<job-id>`. The review requires no MPI launcher.

For a frozen multi-condition plan use the [experiment job](examples/experiment.pbs) and [submission steps](experiments-tutorial.md#3-execute-once). It uses one manager, at most two concurrent serial children and one CPU per child. Set the installed prefix, absolute plan path and queue explicitly. Inspect current queue and node availability before submitting. Use a new allocation for recovery. Keep the original experiment directory.

[Documentation](README.md) · [Download and verify](getting-started.md) · [Example PBS file](examples/kodiak.pbs) · [Scaling guide](../rust/MPI_TUNING_GUIDE.md)

The [native desktop](studio-installation.md) starts local processes. On Kodiak,
submit computational work to PBS. Copy back the complete run tree for
[inspection](studio-results.md). Use a graphical workstation for interactive
work. Launching the GUI does not request a scheduler allocation.

The [example job](examples/kodiak.pbs) starts the two-molecule model in
serial mode, saves step 3, then resumes on two MPI ranks on one host. It
joins the two count tables and retains the inputs. This is a short
installation check. Use [measured layouts](../rust/MPI_TUNING_GUIDE.md#where-to-start)
to choose resources for a longer study.

To continue across separate jobs, use the [study driver and PBS segment template](studies.md#submit-separate-pbs-jobs).
It records the exact inputs, seed, executable and job history and can join
count tables after the last successful segment.

Check `groove doctor --json` inside the allocation after loading the
matching runtime. A PBS wrapper can appear without an MPI implementation
version. Use the package's `check-mpi.sh` to test the actual launch.
For headless analysis save an SVG with [the serial tool](visualization.md).
Copy completed results to a machine with a display for [Studio](studio.md).

## Prepare a study directory

Keep the checkout, the extracted package and the study in separate
directories on storage visible to the compute nodes. Use PBS for builds,
archive extraction, MPI and simulations. On a login node you can inspect
queues, prepare a job and read completed results.

1. In a compute allocation, follow [Verify and extract](getting-started.md#verify-and-extract-one-binary-package)
   with `variant=-ompi5` and the `-ompi5.tar.gz` archive. The `-ompi4.tar.gz` archive works with
   the corresponding runtime. A serial archive has no `OPENMPI_MAJOR` file.
2. Start at the repository root with [`kodiak.pbs`](examples/kodiak.pbs)
   available. The script needs the extracted package at run time. It does
   not read the checkout or build new executables.
3. Check all six eligible queues before each submission. Choose an enabled,
   started queue with a short backlog and two free CPU slots on the same
   host. See [queue selection](../rust/TESTING.md#queue-selection).

```bash
qstat -Q zeke maggard rose craven capybara kevlishvili
pbsnodes -av -F json
```

## Submit from Bash

Set `prefix` to the absolute path of the extracted Open MPI package. The
script reads its MPI major version, selects the matching Kodiak runtime
and checks the linked libraries. Start from a clean shell.

```bash
prefix="$HOME/Apps/GROOVE/v1.2.0-ompi5"
script="$PWD/docs/examples/kodiak.pbs"
study="$HOME/groove-runs/first-pair"
mkdir -p "$study/target/pbs-logs"
cd "$study"
read -rp 'Selected queue ' Q
job=$(qsub -q "${Q:?select a queue}" -o target/pbs-logs/ \
  -v "GROOVE_PREFIX=$prefix" "$script")
echo "$job"
```

## Submit from Fish

Use this alternative from the repository root for the same job. The
scheduler runs the Bash script in either case. No Fish startup changes
are required.

```fish
set prefix "$HOME/Apps/GROOVE/v1.2.0-ompi5"
set script "$PWD/docs/examples/kodiak.pbs"
set study "$HOME/groove-runs/first-pair"
mkdir -p "$study/target/pbs-logs"
cd "$study"
read -P 'Selected queue ' Q
set job (qsub -q "$Q" -o target/pbs-logs/ -v "GROOVE_PREFIX=$prefix" "$script")
echo "$job"
```

## Read the result

Keep the full job ID, including its server suffix. Run these commands
from the study directory after the job finishes in either shell.

```bash
qstat -xf "$job" | grep -E 'job_state|Exit_status'
tail -n 8 "target/pbs/$job/job.log"
head -n 2 "target/pbs/$job/counts.csv"
wc -l "target/pbs/$job/counts.csv"
```

Look for `Exit_status = 0`, `exit=0` and 12 lines in `counts.csv`
(one header and 11 observations). A queued job has no run directory yet.
If setup fails before redirection, check the scheduler history and
`target/pbs-logs/`. Keep that directory until every submitted job finishes.

| Path under `target/pbs/$job/` | Purpose |
|---|---|
| `input/` and `inputs.sha256` | Copies of the four model files and their checksums |
| `BUILD.txt`, `hosts.txt` and `job.log` | Binary revision, allocated hosts, runtime and progress |
| `first/restart.rsdat` | Checkpoint written by the serial segment |
| `second/restart.rsdat` | Final checkpoint from the two-rank segment |
| `counts.csv` | Counts in chronological order with the shared endpoint included once |

To compare with an uninterrupted run, follow [the serial example](getting-started.md#run-the-two-molecule-example)
in a compute allocation using the same files, seed and release. Compare its
`full/restart.rsdat` with `second/restart.rsdat` and its
`full/copy_numbers_time.dat` with `counts.csv` using `cmp`.

## Adapt the example

- For a private copy of this example, add `,PAIR_DIR=/absolute/path` to
  the `-v` argument. The directory must contain `short.inp`, `A.mol`,
  `R.mol` and `contact.txt`. For another model, copy the script and change
  the input list, file names, coordinates, seed, step limits and resource
  request together.
- The example uses shared communication on **one host**. Changing only
  `select` would leave its host and transport settings restricted to one
  machine. Use [the two-host job](../rust/MPI_COMPATIBILITY.md#pbs-with-two-hosts)
  and check the [transport guidance](../rust/MPI_TUNING_GUIDE.md#kodiak-transport)
  before crossing nodes.
- For a source checkout, [`rust/pbs/run.pbs`](../rust/pbs/run.pbs)
  builds and runs the serial solver. Submit it from the checkout root
  using [the source example](../rust/README.md#pbs-on-this-cluster).
  Keep long-lived results outside any build directory you may clean.
- For spatial domain decomposition, retain the [manifest and all shards](../rust/mpi/README.md#distributed-checkpoints-output-and-load-balancing).
  The serial checkpoint example above covers deterministic execution.
