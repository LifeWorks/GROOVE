# Run a reproducible study

For grouped conditions with independent seeds, use [parameter studies](experiments.md). This page covers the existing single-trajectory driver, including parallel backends.

[Documentation](README.md) · [PBS template](examples/study.pbs) · [Native solver flags](../rust/README.md#command-options)

For a local set of independent replicas use [native Simulation](studio-simulation.md).
For named studies, scheduled submission or MPI, `groove-study` is an optional Linux driver for
serial, Rayon and single-host deterministic Open MPI runs. It uses the
installed Rust solver, native checkpoints and `nerdss-data`. You can use
the driver bundled with v1.1.0 or add it to a v0.4.0 installation.

Use it when you want a fixed input snapshot, separate output for every
attempt and a record of the exact command, seed, executable and PBS job.
For distributed domains, multi-host MPI, C++ import or edits during a
restart, use the [solver directly](../rust/README.md). Those modes have
different input or checkpoint requirements.

## Install or select a package

The driver needs Python 3.9 or newer with its standard library. The Linux
installer uses `tar` and `sha256sum`. Open MPI packages also need Bash and
the matching external MPI installation. Running the Rust executables
directly requires no Python.

**Already unpacked a v1.1.0 binary package?** In the directory containing
`BUILD.txt` and `bin/groove-study`, set `prefix="$PWD"` and
`driver="$prefix/bin/groove-study"` in Bash. Run `"$driver" doctor` in
the allocation and skip to [Start and resume](#start-and-resume).
The package keeps the guides and PBS templates together under `src/docs/`.

**Installing from a source checkout?** Download one [binary package and SHA256SUMS](getting-started.md#choose-a-package)
from the same trusted release into a directory. The following Bash commands
start at the v1.1.0 checkout root and select Open MPI 5. Use PBS for installation, verification
and simulation on Kodiak. Set `downloads` to the directory with the two files.

```bash
downloads="$HOME/Downloads"
archive=$(awk '$2 ~ /-x86_64-unknown-linux-gnu-ompi5[.]tar[.]gz$/ {print $2}' "$downloads/SHA256SUMS")
prefix="$HOME/Apps/GROOVE/ompi5-study"
python3 rust/tools/groove-study install "$downloads/$archive" "$prefix"
driver="$prefix/bin/groove-study"
"$driver" doctor
```

The installer checks the archive and the extracted manifest, runs the
program help commands and checks MPI selection for MPI archives. It adds
the driver beside the binaries when the package predates the tool. It
requires a **new destination** and leaves shell startup files alone.
For a local package build, add `--checksums "$archive.sha256"` with the
path to the checksum sidecar created by the packaging job.

Already have an extracted v0.4.0 package? Set `driver="$PWD/rust/tools/groove-study"`
in the checkout and `prefix` to the installation. Use `"$driver" doctor --prefix "$prefix"`.
Published v0.4.0 archives omit the driver. The PBS template below expects
the installation produced by `install` or an unpacked v1.1.0 binary package.

## Start and resume

Keep one model in a dedicated input directory. This example copies the
four files from the included contact model. Set `study` to a new path
outside the input directory, on storage that persists between jobs.

```bash
base=$(mktemp -d "$HOME/groove-study.XXXXXXXX")
inputs="$base/model"
study="$base/trial"
mkdir "$inputs"
cp "$prefix"/example/{short.inp,A.mol,R.mol,contact.txt} "$inputs/"
"$driver" start "$study" --prefix "$prefix" --inputs "$inputs" \
  -f short.inp -c contact.txt -s 123 --until 3
"$driver" status "$study" --verify
"$driver" resume "$study" --until 10
"$driver" counts "$study" > "$base/counts.csv"
```

`start` copies the directory, records the model and explicit seed, checks
the input and runs the first segment. File names after `-f` and `-c`
are relative to `--inputs`. Use regular files with relative references
inside that directory. External file references are outside the snapshot.
The driver rejects symlinks and a study nested inside its own inputs.
Set `--nerdss-1.4` only at the start to retain that profile for all segments.

`resume` uses the saved configuration and latest successful checkpoint.
`--until` is the absolute final step. In this example the second segment
advances seven steps. `counts` writes a single CSV to stdout, omitting
failed attempts and removing the shared boundary through `nerdss-data join`.
Expect 11 observations and a header for this example. Each model retains
its original output schedule.

## Choose a layout

| Options for `start` or `resume` | Program | Required installation |
|---|---|---|
| `--ranks 0 --workers 1` | `groove` | Any CPU package |
| `--ranks 0 --workers 4` | `groove-rayon` | [Standalone Rayon binary](../rust/rayon/README.md) in the same `bin/` before starting the study |
| `--ranks 2 --workers 1` | `groove-mpi` | Matching Open MPI package |
| `--ranks 2 --workers 2` | `groove-hybrid` | Matching Open MPI package and at least four CPUs |

New studies default to serial. Omitted layout options on resume inherit
their previous values. Use both options when switching modes. The driver
starts MPI on one host with the package's runtime selector, OB1 and local
shared communication. It leaves CPU placement to the allocation. Choose
enough CPU cores for all workers and enough `mpiprocs` for all ranks.

## Submit separate PBS jobs

From the checkout root in Bash (or the `src/` directory inside a
v1.1.0 binary package), set `prefix`, `inputs` and `base` to
absolute paths on shared storage. Use a new study name. Check
[queue availability](kodiak.md#prepare-a-study-directory) before each job.
The supplied template requests two cores on one host. Adjust its resource
directives for a larger job.

```bash
script="$PWD/docs/examples/study.pbs"
cd "$base"
mkdir -p target/pbs-logs
study="$base/pbs-trial"
read -rp 'Selected queue ' Q
first=$(qsub -q "${Q:?}" -o target/pbs-logs/ \
  -v "GROOVE_PREFIX=$prefix,ACTION=start,STUDY=$study,INPUTS=$inputs,MODEL=short.inp,COORDS=contact.txt,SEED=123,UNTIL=3" \
  "$script")
echo "$first"
```

Wait for `Exit_status = 0` in `qstat -xf "$first"` and `exit=0` in
`target/pbs/$first/job.log`. In the same shell, use a matching Open MPI
package for this two-rank continuation.

```bash
read -rp 'Selected queue ' Q
second=$(qsub -q "${Q:?}" -o target/pbs-logs/ \
  -v "GROOVE_PREFIX=$prefix,ACTION=resume,STUDY=$study,UNTIL=10,RANKS=2,WORKERS=1" \
  "$script")
echo "$second"
```

Omit seed, coordinates, input and profile when submitting a continuation.
The template writes the job log and `status.json` under `target/pbs/$job/`
in the submission directory. The study and its checkpoints stay at `$study`.

## Inspect or recover a run

| Path inside the study | Contents |
|---|---|
| `inputs/` and `study.json` | Snapshot, configuration, binary paths, source revision when available and SHA-256 digests |
| `history.json` | Ordered attempts with command arguments, host, job ID, layout, elapsed time, result and file digests |
| `segments/0001/run.log` | Solver output and diagnostics for the first attempt |
| `segments/0001/output/` | Original native outputs, including `restart.rsdat` when the run finishes |

Use `status --json` for a machine-readable summary. Add `--verify` to
recheck the input snapshot, recorded executables and latest successful
checkpoint. The driver checks those files before continuing and checks
each count table before joining it. Store the entire study and keep the
recorded installation path available.

In Fish, the installed driver can read the same study. Set the two paths
to the installed directory and the study created above.

```fish
set prefix "$HOME/Apps/GROOVE/ompi5-study"
read -P 'Full study path ' study
"$prefix/bin/groove-study" status "$study"
"$prefix/bin/groove-study" counts "$study" | sed -n '1,12p'
```

Only one process may write a study at a time. If a continuation fails,
read the latest attempt's log, correct the job settings and run `resume`
again. A new attempt uses the last successful checkpoint. A failed first
segment has no checkpoint to resume from. Keep its diagnostics and start
in a fresh directory. If an input or binary changed, restore the recorded
version or start a different study.
