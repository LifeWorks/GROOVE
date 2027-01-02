# Verification guide

[Review qualification](MULTI_COLUMN_REVIEW_ACCEPTANCE.md) uses the
[fixed matrix](MULTI_COLUMN_REVIEW_MATRIX.tsv) and [recorded inputs](reports/review12/).
Run `review12.pbs` with the reviewed revision and a private copy of the
completed study. The `cli` stage also uses the saved continuation control.
Use the guide, installed reader and native archive checks for new deliveries.
The nine-task execution example is unnecessary for reviewing historical outputs.

The [experiment matrix](EXPERIMENTS_MATRIX.tsv) lists the fixed nine-stream fixture, recovery checks and installed-client gates. See the [evidence index](reports/experiments11/) for diagnostics and retained failures. Run the PBS drivers on the selected branch only.

## Stable 1.0 qualification

Use the [six gates](STABLE_RELEASE_PLAN.md), [candidate runbook](RELEASE_MAINTENANCE.md)
and [job ledger](reports/stable10/jobs/index.tsv). The [interface comparison](reports/stable10/interfaces/)
and [new project](reports/stable10/first-run/) complement the existing
workflow tests. Preserve the [0.9 control](reports/stable10/jobs/381606.log.txt)
for the full-run and checkpoint comparison. Keep the first preflight
failure and the verified correction for [#727](reports/stable10/jobs/381747.log.txt).

## Portable models in 0.9.0

[PBS 381450](reports/release-090/) checked the release downloads, command examples,
native desktop model transfer, restart and offline Python installation.
Use the [release driver](reports/release-090/verify.pbs) in `public` mode for
the two manifests and their thirteen downloads.

[Plan](MODELING_INDEPENDENCE_PLAN.md) · [PBS receipts](reports/studio09/jobs/index.tsv)
· [User workflow](../docs/studio-model-projects.md)

Select the six queues by current availability. Pin `REVISION` to the full
commit on `feature/modeling-independence`. Use [modeling.pbs](pbs/modeling.pbs)
with `STAGE` set to `model` for the fixed run, `members` for file aliases,
`python` for both installations, `geometry` for editing and camera motion,
`launch` for native preference and a complete transfer, `display` for
frame checks or `interfaces` for the reviewed source comparison.
Run GUI checks in the job display. Do not use the login node.
[Installation tests](pbs/native_install.sh) read the shipped guides and
compare the model, stored seed, outputs and archived continuation.
[Hosted checks](tools/desktop_platform.py) separate basic window evidence
from an end-to-end interaction test.

## Native 3D in 0.8.0

[PBS 379440](reports/release-080/) verified the final release links, archive digests, fresh offline installation, Bash and Fish trajectory replay, reference snapshots and serial continuation. [The release driver](reports/release-080/verify.pbs) also provides a public download check.

Use the [six recorded tasks](NATIVE_3D_PLAN.md) and [PBS register](reports/studio08/).
The [trajectory driver](pbs/trajectory.pbs) runs focused development stages.
The `tracks` fixture compares an unbroken run with a native continuation.
Use its `DATA_JOB` directory and the `LARGE_JOB` directory from `large_data`
to replay the X11 tests. The two fixture tests marked for a PBS input run
in the focused stage with `--include-ignored`. Use the existing six-queue
selection and a committed `REVISION`.

For the installed controls set `BUILD_ARCHIVE=1` on [studio_native.pbs](pbs/studio_native.pbs).
[The external install check](pbs/native_install.sh) runs the fresh 3D
workflows with a private home and empty application PATH under Xvfb.
The [independent reader](pbs/trajectory_verify.py) compares source
coordinates, projected points, plot selections and exported pixels.
Use the retained logs for unchanged code. A fresh target is required for
different source trees when comparing a reader fix.

[PBS 379279](reports/studio08/jobs/379279.log.txt) compared named
test results from 379266 with 378845 and compared the installed PNGs
from 379261 byte for byte. [The reader](pbs/trajectory_evidence.pbs)
requires those original directories and the matching Git objects.
For a checkout without the raw PBS directories, use the saved
[test names](reports/studio08/delivery/serial-checks.tsv),
[workflow criteria](reports/studio08/delivery/contracts.tsv) and
[image digests](reports/studio08/delivery/captures.tsv).
The [failed automatic Linux runs](reports/studio08/scheduling/) and
[Qt control](reports/studio08/qt/) are retained with their corrections.

## GROOVE 0.7.0 desktop

[Release verification](reports/release-070/) records the final archive and
download checks. [PBS 379215](reports/release-070/379215.log.txt) exercised
the documented desktop launch in Bash and Fish, the serial restart example
and an offline Python installation in fresh directories.

Start with [the acceptance register](NATIVE_STUDIO_DEFINITION_OF_DONE.md),
[actions and evidence](NATIVE_STUDIO_INTERACTION_TESTS.md), the
[scientific comparisons](NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md) and
[the package checklist](NATIVE_STUDIO_RELEASE_CHECKLIST.md).
Use `rust/pbs/native_workbench.pbs` for specific changes and
`rust/pbs/studio_native.pbs` with `BUILD_ARCHIVE=1` for the locked
source and installation. Set `REVISION` to a committed object. Submit
from the worktree with `target/pbs-logs` in place. The job retains input,
commands and XTest output in its own job directory. Never run interactive
qualification or a solver on a login node. Reserve a common revision
for the final integrated jobs. A historical matrix is supporting
evidence only for paths that are unchanged.

## GROOVE 0.6.0 Studio checks

[Release installation](reports/release-060/) records the final manifest,
the tagged guides and the fresh serial and Python installations on PBS
378685. The application binaries and wheels have the same digests as
the accepted candidate.

See [the frozen register](STUDIO_REMAINING_WORK.md), [acceptance criteria](STUDIO_DEFINITION_OF_DONE.md)
and [wheel checks](PYTHON_WHEEL_VALIDATION.md). Use [the Studio PBS driver](pbs/studio.pbs)
for affected profile, movie, interchange, desktop, CLI and migration
cases. Preserve the exact revision and stage variables in the job index.
[Isolation](reports/studio06/profiles/), [media](reports/studio06/media/),
[13-notebook migration](reports/studio06/migration/), [desktop](reports/studio06/desktop/),
[native preview](reports/studio06/native/) and [diagnostics](reports/studio06/doctor/)
have separate targeted receipts. Use the same node for the
[paired timing job](pbs/studio_perf.pbs). Build from one revision for
the final package pass. Keep the original 0.5.0 checks and failure logs
below. Hosted qualification is limited to native platforms absent on
Kodiak. Do not infer a platform pass from a build artifact alone.

### Candidate assembly

1. Select one product revision on `feature/studio-independence`.
   Use it as `REVISION` for each builder. On Kodiak, prepare
   `target/pbs-logs` and select an eligible queue at submission time.
   Keep the previous 0.5.0 run directories. [Targeted evidence](reports/studio06/)
   records the installed profiles, caches and previous job numbers.
2. Use [package.pbs](pbs/package.pbs) with `INCLUDE_MPI=0`, then with
   `INCLUDE_MPI=1` and each `GROOVE_OPENMPI` value 4 and 5.
   [Offline parallel source](pbs/thread_package.pbs), [optional Python](pbs/io05_python_package.pbs)
   and [viewer](pbs/studio_native.pbs) with `BUILD_ARCHIVE=1` each
   have separate builders. Run [the unchanged-core and serial checks](pbs/release_check.pbs)
   once alongside these six builds. Independent jobs may overlap.
3. Give [the local collector](pbs/io05_collect.pbs) the six complete
   PBS IDs including server suffix. Pass its ID to [installed checks](pbs/io05_accept.pbs)
   and its archived files and Rayon installation to [the study tests](pbs/study_check.pbs).
   The [installed walkthrough](pbs/studio_readback.sh) checks the packaged
   guides, upgrade, independence, scripts, notebook, desktop and aliases.
   Exercise the [Kodiak guide](../docs/kodiak.md) on the extracted MPI package.
4. Keep native [build records](CROSS_PLATFORM_BUILD.md) and run the
   [final collector](pbs/studio_candidates.pbs) with the four complete
   local job IDs and Actions run ID. [Staging](tools/studio_candidates.py)
   rejects mismatched source or digest, a failed build, a missing readback,
   and any cancellation without explicit service evidence. Only verified
   files enter the local inventory. No step publishes them.

## GROOVE 0.5.0 integration

Start from the [frozen contracts](IONERDSS_DEFINITION_OF_DONE.md).
Use `python3 -B rust/tools/io_coverage.py --git` to validate the register
against its pinned objects. Add `--final` for the completed candidate.
Use the [queue selection rules](#queue-selection) for compilations,
numerical checks, example execution and packaging. Keep each submission
under its own `target/pbs/$PBS_JOBID`. Consult [the recorded inputs](reports/io05/performance/)
before considering any new large runs. Both timing rounds are complete.

The [focused driver](pbs/io05.pbs) accepts a full `REVISION` and one
`STAGE`. The development checks used the following groups.

| Stage | What it covers |
|---|---|
| `readers`, `model`, `batch`, `batch-api`, `cli`, `rustdoc` | Rust reader, editor, batch control, optional spatial and replica APIs, historical commands, Fish and Bash, API pages |
| `pybuild`, `pyextras`, `pyanalysis`, `pyapi` | The extension, four stand-alone Python installations, full tables and export names |
| `pymodel`, `pybatch`, `pystop` | Python project operations, two-run restart and cancellation |
| `pyobjects`, `pynumerical`, `pynotebook` | Saved objects, numerical controls and an isolated kernel |
| `pymedia`, `pyviewers`, `pygui` | GIF, MP4, Simularium, external viewer hosts and desktop event loops |

Use [the dependency inventory](reports/io05/environment/) and
[the viewer setup](reports/io05/viewers/) for the original local paths.
The focused driver is for this development checkout. Set `BRIDGE_ROOT`,
`STACK_ROOT`, `GROOVE_TEST_SERIAL` or the [display variables](pbs/io05_media.sh)
when relocating a check. A previous wheel may be reused only after matching
all build inputs. The [packaging driver](pbs/io05_python_package.pbs)
instead uses `PYO3_VENDOR`, `WHEELHOUSE` and `CODEC_WHEELS` for its
offline materials. Its `WHEEL_PROBE=1` path is only a development check.

[The tested guides](reports/io05/guides/) and [release instructions](releases/v0.5.0.md)
separate CPU distribution, offline source and wheel readback. The
[initial integration run](reports/io05/initial/) found #677. The
[only program change](reports/io05/batch-api/) was checked on the affected
paths before rebuilding all six files. Use the [installed results](reports/io05/delivery/)
and [exact jobs](reports/io05/delivery/jobs.tsv) before considering a rerun.

### Reproducing the candidate checks

Keep all job outputs. Read the job index from the evidence checkout.
For a repeat on Kodiak, use the script from the recorded revision, one
currently available queue per job and the existing output directory
convention. The invocation below is the shape of the executed commands.
Use the full SHA and comma-separated arguments from the matching row.
Where the row gives `-` omit the comma and following arguments. For
dependent checks use the new successful parent IDs and absolute paths.

```bash
mkdir -p target/pbs-logs
rev=0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a
qsub -q "${Q:?choose a free queue}" -o target/pbs-logs/ -v "REVISION=$rev,STAGE=batch-api" rust/pbs/io05.pbs
```

| Original PBS jobs | Script and inputs |
|---|---|
| 378434 and 378435 | [Default suite](pbs/release_check.pbs) and [commands](pbs/groove_commands.pbs) at the original fba9813b, retained for provenance. |
| 378436 and 378437 | `STAGE=batch-api` as above and `groove_commands.pbs` without additional arguments at 0e86fd99. |
| 378439, 378440 and 378442 | [CPU builder](pbs/package.pbs) with `INCLUDE_MPI=1,GROOVE_OPENMPI=5`, `INCLUDE_MPI=1,GROOVE_OPENMPI=4` and `INCLUDE_MPI=0` respectively. |
| 378441 and 378443 | [Parallel source](pbs/thread_package.pbs) with `GROOVE_OPENMPI=5` and [Python builder](pbs/io05_python_package.pbs) with the private caches above. |
| 378445 | [Collect](pbs/io05_collect.pbs) only after all five builds. Use the full PBS IDs for `SERIAL_JOB`, `OMPI4_JOB`, `OMPI5_JOB`, `PARALLEL_JOB` and `WHEEL_JOB`. |
| 378446 | [Installed verification](pbs/io05_accept.pbs) takes `COLLECTION_JOB` including the server suffix. Keep the 0.4.1 control, private X11 libraries and independent OVITO and PyMOL environments available. |
| 378447 | [Study check](pbs/study_check.pbs) takes `BUILD_REVISION` equal to `REVISION`. Set `ARCHIVES` and `RAYON_PREFIX` to the absolute `packages` and `rayon` directories in the collection job. |

For a read-only review, use `python3 -B rust/tools/io_coverage.py --git --final`,
`python3 -B rust/tools/issue_resolution.py --git HEAD` and compare the
[artifact manifest](reports/io05/delivery/SHA256SUMS) with the retained
copies. Neither check launches a simulation.

[Documentation index](../docs/README.md) · [Quick checks](#quick-checks) · [Acceptance criteria](#what-the-tests-establish) · [Queue selection](#queue-selection) · [Where job output goes](pbs/README.md)

For a fresh installation, [compare a split run with a continuous one](../docs/getting-started.md#resume-and-compare)
or [run the two-rank PBS example](../docs/kodiak.md). For a change to the
solver, start with the affected checks below. Older entries record the
commands and job IDs used for previous releases. Use the [command map](MPI_COMPATIBILITY.md#command-names)
and select a queue from current availability when reproducing them.

## ioNERDSS analysis

The [reader](IONERDSS.md) builds with the Rust standard library and the
existing workspace. From a full checkout, submit the focused checks with
the [usual queue selection](#queue-selection). These tests include
multi-type data, repeated times, distinct event weights and empty frames.

```bash
mkdir -p target/pbs-logs
rev=$(git rev-parse HEAD)
qsub -q "${Q:?select an available queue}" -o target/pbs-logs/ \
  -v "REVISION=$rev" rust/pbs/ionerdss.pbs
```

The optional [reference comparison](reports/ionerdss/README.md) uses
Python 3.12.8 and a separate ioNERDSS 2.2.5 checkout. For the original
environment use the job's virtual environment and the six files identified
by [digest](reports/ionerdss/377792.files.sha256). To regenerate them, run
the following on a compute node from a full checkout of this branch.
Use the serial `groove` from the [v0.4.1 downloads](releases/v0.4.1.md) and
an empty directory visible on compute nodes. The dependency list is only
for running the reference calculations.

```bash
set -eu
export SAMPLES="$PWD/target/pbs/${PBS_JOBID:?}/io-samples"
mkdir -p "$SAMPLES/one" "$SAMPLES/two"
test "$(groove --version)" = 'groove 0.4.1'
fixture=rust/tests/fixtures
groove -f "$fixture/sites/replay/model.inp" -c "$fixture/sites/replay/coords.txt" \
  -s 123 --out "$SAMPLES/one/DATA"
groove -f "$fixture/gui/bind.inp" -s 207 --out "$SAMPLES/two/DATA"
manifest="$PWD/rust/reports/ionerdss/377792.files.sha256"
(cd "$SAMPLES" && sha256sum --strict --check "$manifest")
python3.12 -m venv "$SAMPLES/venv"
export REFERENCE_PYTHON="$SAMPLES/venv/bin/python"
"$REFERENCE_PYTHON" -m pip install --only-binary=:all: \
  -r rust/reports/ionerdss/reference.txt
printf '%s\n' "$SAMPLES" "$REFERENCE_PYTHON"
```

Set `SAMPLES` and `REFERENCE_PYTHON` in the submission shell to the printed
paths. Set `IONERDSS_SRC` to the absolute checkout root containing the
[reference package](IONERDSS.md#reference). Pass the module library path if
the Python interpreter needs it. For example, on Kodiak with Python 3.12.8
and the corresponding library directory, use the following from Bash.

```bash
mkdir -p target/pbs-logs
qsub -q "${Q:?select an available queue}" -o target/pbs-logs/ \
  -v "REVISION=$(git rev-parse HEAD),REFERENCE_PYTHON=${REFERENCE_PYTHON:?},IONERDSS_SRC=${IONERDSS_SRC:?},SAMPLES=${SAMPLES:?},LD_LIBRARY_PATH=/usr/local/python/3.12.8/lib" \
  rust/pbs/ionerdss.pbs
```

For an existing allocated shell, run the [script](tools/ionerdss_reference.py)
with the built reader, sample root and a fresh comparison directory.
The reports distinguish the 15 ioNERDSS calculations from two raw matrix
checks for [#652](https://github.com/LifeWorks/GROOVE/issues/652).

To exercise the Python launcher with the existing serial release and a
fresh optimized build of the new Rust reader, set `GROOVE_BIN` to the
absolute path to the v0.4.1 serial executable. Use the same checkout
and Python environment. This job needs no saved sample output.

```bash
mkdir -p target/pbs-logs
qsub -q "${Q:?select an available queue}" -o target/pbs-logs/ \
  -v "REVISION=$(git rev-parse HEAD),REFERENCE_PYTHON=${REFERENCE_PYTHON:?},IONERDSS_SRC=${IONERDSS_SRC:?},GROOVE_BIN=${GROOVE_BIN:?},LD_LIBRARY_PATH=/usr/local/python/3.12.8/lib" \
  rust/pbs/ionerdss_entry.pbs
```

[This example](examples/ionerdss_workflow.py) compares the default
seed against explicit seed 1. See the [launch caveats](IONERDSS.md#use-the-python-launcher-with-groove).

## Study driver and command checks

For the [study workflow](../docs/studies.md), see the [recorded results](reports/workflow/README.md)
before scheduling a repeat. The [serial integration tests](tools/test_groove_study.py)
use the real executables from `target/debug` after `cargo test --locked --offline`.
To use a different build, set `GROOVE_TEST_BIN` to its absolute `bin` directory
and run `python3 -B rust/tools/test_groove_study.py -v`.

For the Kodiak checks, work from a clean development checkout with
the [published v0.4.0 CPU archives](reports/9aha/SHA256SUMS) and their
`SHA256SUMS` in one folder. The first job builds the commands from the
selected revision. The second installs the three published packages using
the driver from that revision. Select a queue with four available cores
before each submission.

```bash
mkdir -p target/pbs-logs
rev=$(git rev-parse HEAD)
read -rp 'Selected queue for command tests ' Q
qsub -q "${Q:?}" -o target/pbs-logs/ -v "REVISION=$rev" rust/pbs/groove_commands.pbs
read -rp 'Absolute directory containing the release files ' archives
read -rp 'Selected queue for package tests ' Q
qsub -q "${Q:?}" -o target/pbs-logs/ \
  -v "REVISION=$rev,ARCHIVES=${archives:?}" rust/pbs/study_check.pbs
```

For the v0.4.1 packages, use the matching download directory, including
`SHA256SUMS`, and append `,BUILD_REVISION=$build` inside the second
`-v` argument. Set `build` to the full commit from `BUILD.txt`. Omitting
`BUILD_REVISION` selects the original v0.4.0 compatibility test.

For the optional local Rayon comparison, append `,RAYON_PREFIX=$prefix`
inside the second `-v` argument. The prefix needs `groove`, `groove-rayon`
and `nerdss-data` together under `bin/`. The [two-job example](../docs/studies.md#submit-separate-pbs-jobs)
uses installed programs and persists the study outside both PBS output folders.

## 0.4.0 release commands and defaults

Use [the command check](reports/9agz/README.md) to verify `groove`, the four MPI names, the local Rayon command and their historical entry points. [Deployment checks](reports/9aha/README.md) cover the updated archives. To reproduce the packaging jobs use `REVISION=9d047caa4739c48b9f0135a1fbdb0d12a25dfd23`. The [release notes](releases/v0.4.0.md) distinguish the build revision from the tagged repository. Run the [Bash, Fish and PBS guide driver](pbs/mpi_examples.pbs) in its ordinary mode and with `TEST_TUNING=1` for the two tuning layouts. A clean Kodiak shell selects rsmpi with Open MPI 5. Explicit Open MPI 4 and the direct adapter tests are retained. Historical regression drivers that explicitly request the previous command names keep testing the original adapters. For the renamed archives use [the 377356 readback](reports/9ahb/README.md) from [the revision and dependency check](pbs/groove_receipt.pbs) and `python3 -B rust/reports/9aha/check.py`. The old `evidence.pbs` is specific to historical serial and `-mpi` archive pairs. It predates separate Open MPI 4 and 5 packages.

## 0.4.0 bounded acceptance

The [protocol](PERFORMANCE_BASELINE.md) and [fixture schedule](pbs/perf_plan.py) apply to the native and rsmpi studies together. Check the existing results first. The [adapter comparison](MPI_BACKEND_FEATURE_MATRIX.md) distinguishes direct functionality, inherited behavior and future proposals. All simulation, build and package jobs on Kodiak use PBS. Use a clean checkout of `feature/parallel-performance` and select eligible nodes from zeke, maggard, rose, craven, capybara and kevlishvili by current load. No queue is preferred over a less busy suitable allocation.

| Affected requirement | Retained evidence and 0.4.0 checks |
|---|---|
| P0, P1, P2 | [Serial and 1.4 baselines](reports/9agi/README.md), [three targeted changes](reports/9agt/README.md), [optimized C++ controls](reports/9agv/controls.tsv) and [release installation](reports/9aha/README.md) |
| P3, P4, P5, P6 | [Existing worker equivalence and migration](reports/9aca/README.md), [build contracts](reports/9agu/README.md), [contact and restart paths](reports/9agw/README.md) and [shared placement records](reports/9agv/README.md) |
| P7, P8, P9, P10 | [Spatial and sparse contracts](reports/9agu/README.md), [changes in search reach](reports/9agt/README.md), [cross-domain event oracle and population output](reports/9agw/README.md) |
| P11 | [377241 historical rotation table and intervals](reports/9agw/README.md) and [scaling protocol](PERFORMANCE_BASELINE.md) |
| Installation and distributions | [Two-host documentation test and release evidence](reports/9aha/README.md), [portable private install](RSMPI_INSTALLATION.md) and [package selection](releases/v0.4.0.md) |

The [integrated report](reports/9agw/README.md) retains the 377239 driver failure. Run `python3 -B rust/reports/9agw/check.py` for a readback of the positive runs, statistical oracle and error cases. The corrective 377243 job tests only error propagation. [377266 and 377268](reports/9agx/README.md) distinguish a guide export error from two successful example runs. Keep the archived 0.3.1 results and original scientific tolerances. Replaying the archived tables with `python3 -B rust/reports/9agv/analyze.py` requires only Python 3.9+ and the full checkout. The program checks, without rewriting, the schedule, repetitions, placements, references, tables and plots. Use `--write` only to regenerate derived files from the recorded samples. The first candidate's package proof uses `python3 -B rust/reports/9agx/check.py` and can include the four local archives via `--archives DIR`. See the [readback job](pbs/perf_receipt.pbs).

## MPI compatibility for 0.3.1

See the [installation and launch guide](MPI_COMPATIBILITY.md), [measurements](MPI_BENCHMARK_REPORT.md) and [release notes](releases/v0.3.1.md). The comparisons keep the 0.3.0 simulation source and the original P11 thresholds.

| Coverage | Evidence |
|---|---|
| Modules, compiler, runtime, PBS and two-host collectives | [377088](reports/9agl/README.md) |
| Open MPI 4 and 5 selection, direct and optional builds, MPICH, hybrid and original P11 intervals | [377095, 377097–377100](reports/9agm/README.md) |
| Contact agreement over 1, 2, 4 and 8 ranks, distributed physical frames, changed-rank restart and downstream output | [377116 and interrupted attempts](reports/9agn/README.md) |
| One warmup and three measured launches per configuration, including local controls | [377122](reports/9ago/README.md) |
| Separate native startup interruption on n100 and n097 and the working assigned-host alternative | [377126, 377134 and 377136](reports/9agp/README.md) |

The [candidate archive report](reports/9agq/README.md) records the clean installation, unchanged default test inventory, 42 original output files, package selection and offline rebuilds. Use `python3 -B rust/reports/9agq/check.py` for the archived results, optionally adding `--archives PATH` for a copy of all four published archives and their SHA256SUMS.

Run the archived checks first. They need Python 3 and Bash, with no MPI launch or Cargo compilation.

```bash
bash rust/mpi/check_selection.sh
bash rust/pbs/check_output.sh
python3 -B rust/reports/9agn/check.py
python3 -B rust/reports/9ago/check.py
```

The CI job also tests the compiler banner parser. To repeat the hardware checks when relevant, prepare the [optional Cargo dependencies](rsmpi/README.md), create `target/pbs-logs` and [choose Q](#queue-selection) separately for each request. Keep each full job ID including its server suffix. All examples start in a clean checkout root. This first block builds the three backends with their own target directories. Change the queue between requests as needed.

```bash
mkdir -p target/pbs-logs
rev=$(git rev-parse HEAD)
qsub -q "$Q" -o target/pbs-logs/ -v "REVISION=$rev,BACKEND=ompi4" rust/pbs/rsmpi_build.pbs
qsub -q "$Q" -o target/pbs-logs/ -v "REVISION=$rev,BACKEND=ompi5" rust/pbs/rsmpi_build.pbs
qsub -q "$Q" -o target/pbs-logs/ -v "REVISION=$rev,BACKEND=mpich" rust/pbs/rsmpi_build.pbs
```

Set `b4`, `b5` and `bm` to the successful job IDs respectively. Each must have an `exit=0` marker and the same full revision. For example, [the recorded verification](reports/9agn/queue.tsv) used `377097.bcm11`, `377095.bcm11` and `377098.bcm11` at build `9916c351` with a later driver. The driver rechecks executable hashes. To test a new checkout use one revision for both values.

```bash
vars="REVISION=$rev,DRIVER=$rev,OMPI4_BUILD=$b4,OMPI5_BUILD=$b5,MPICH_BUILD=$bm"
qsub -q "$Q" -o target/pbs-logs/ -v "$vars,MODE=verify" rust/pbs/mpi_matrix.pbs
```

For a new compatible candidate with a reason to remeasure, use `MODE=benchmark` only after verification. Both modes require two distinct hosts with eight CPU slots each. The job restricts MPI to the allocated hosts and compares every effective CPU mask with a common physical-core list. CPU discovery, process startup and mode propagation errors are retained as failures. The deterministic check compares the complete directory with serial. The distributed check compares physical frames, proposal order, bonds, ownership, histories and continuation against the frozen reference. Only pre-existing diagnostic timing columns differ by design.

The unchanged statistical test runs with `qsub -q "$Q" -o target/pbs-logs/ -v "REVISION=$rev,GROOVE_OPENMPI=5" rust/pbs/domain_rotation.pbs`. Repeat with 4 only when the affected code warrants it. Match all three metrics files to [9fb](reports/9fb/metrics.tsv) and require all 17 equivalence intervals. For documentation checks use [mpi_examples.pbs](pbs/mpi_examples.pbs) with `REVISION` set. Archive testing uses [package.pbs](pbs/package.pbs), [thread_package.pbs](pbs/thread_package.pbs) and the [clean install job](pbs/release_check.pbs).

## 0.3.0 release

The [package report](reports/9agk/README.md) covers five PBS jobs on `666a5f32`. Run `python3 -B rust/reports/9agk/check.py` to verify the committed records. Use [the download check](reports/9agk/README.md#verify) to verify all three archives. The unpacked release solver reproduced the 42 files from the original single-core workloads. The development tests below use the same solver source at `2d0def16`.

## Development checks after 0.2.0

Hardware-intensive checks run in PBS on exported commits. Choose from the five [eligible queues](#queue-selection) at submission. Keep scheduler output in `target/pbs-logs/` and the job tree in `target/pbs/$PBS_JOBID/`. The commands below read committed results only.

* The [extended inventory](reports/9aea/README.md) covers all 63 ignored tests in the released default run. `rust/pbs/extended_checks.pbs` stages the pinned 1.4 references, runs these cases explicitly in release mode and compares each target and test name. Run the default tests separately with `rust/pbs/release_check.pbs`. Count the documentation example once.
* The [point backend comparison](reports/9aeh/README.md) needs `candidate-search`. Use `rust/pbs/batch_cpu.pbs` for this optional feature. The reference backend exercises the local site batches without requiring a device.
* [Per-change performance runs](reports/9aeb/README.md) use `CASE=cpu_compare` in `rust/pbs/upstream_cases.pbs`. The measured blocks alternate order after warmup. Compare the elapsed medians only within each job. Separate jobs can have different CPUs. The [earlier three-way comparison](reports/9ael/README.md) uses `CASE=cpu_review,MEASURE=1,RELEASE_REV=6139f18217fd2c162c96b1689edbff50105455f8` and rotates upstream 1.4, the development solver and v0.2.0. Both Rust builds use `--nerdss-1.4`. Each file must match the [reference manifest](reports/9adr/376254.agreement.tsv). Compare the upstream counts and final coordinates with their own [earlier outputs](reports/9adz/README.md).

* The [four-program comparison](reports/9agj/README.md) sets `START_REV=8fb33ad5874a210c585d7078c44b7a10a8f364d9` and `START_REPORT=9afj/376869`. The driver checks the starting executable against the digest from the [previous comparison](reports/9afj/README.md) before timing. Keep the [full job variables](reports/9agj/queue.tsv), select an idle CPU host and rotate the four programs through all positions after warmup. The three Rust programs must match all 630 scheduled files. The upstream run must match its earlier raw counts and coordinates, including the repeated endpoint.
* For the rsmpi box fixture, run the [two backend requests](reports/9aev/queue.tsv) with the corrected [PBS driver](pbs/rsmpi_build.pbs). Rebuild the profile table with `python3 -B rust/tools/rsmpi_profiles.py target/pbs/JOB.bcm11/profiles` using the numeric job ID. Use the individual rank streams for all totals. The merged output from 376513 failed this check even though its simulation files matched. See [#637](reports/9aev/README.md).

The first two commands after `set` verify the [frozen development solver](reports/9agi/README.md) and the [four-program measurements](reports/9agj/README.md). They reconcile individual rsmpi rank logs and the executable digests across jobs. The loop includes the [reverted batch trial](reports/9afq/README.md). [376994](reports/9afn/README.md) and [377023](reports/9afr/README.md) failed during development builds and have no timing data. The earlier reports and controls are retained below.

```bash
set -eo pipefail
python3 -B rust/reports/9agi/check.py
python3 -B rust/reports/9agj/check.py
cmp rust/reports/9afk/376983.agreement.tsv rust/reports/9afu/377032.agreement.tsv
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9afu/377032.agreement.tsv)
for stage in 9af{k,n,r,u} 9ag{i,j}; do
    (cd "rust/reports/$stage" && sha256sum --check --strict --quiet logs.sha256)
done
python3 -B rust/reports/9afi/check.py
python3 -B rust/reports/9afj/check.py
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9aew/376811.agreement.tsv)
(cd rust/reports/9aew && sha256sum --check --strict --quiet logs.sha256)
python3 -B rust/reports/9aet/check.py
python3 -B rust/reports/9aeu/check.py
python3 -B rust/tools/test_rsmpi_profiles.py
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9aem/376472.agreement.tsv)
python3 -B rust/reports/9aek/check.py
python3 -B rust/reports/9ael/check.py
python3 -B rust/tools/extended_checks.py rust/reports/9aea/376427.log.txt | diff -u rust/reports/9aea/376427.results.tsv -
for stage in 9aeb 9aec 9aed 9aee 9aef 9aei 9aej 9aen 9aeo 9aep 9aeq 9aer 9aes 9aex 9aey 9aez 9afa 9afb 9afc 9afd 9afe 9aff \
    9afl 9afm 9afo 9afp 9afq 9afs 9aft 9afv 9afw 9afx 9afy; do
    dir="rust/reports/$stage"
    python3 -B rust/tools/check_cpu_changes.py "$dir" | diff -u "$dir"/*.summary.tsv -
    (cd "$dir" && sha256sum --check --strict --quiet logs.sha256)
done
```

The [rate-cache experiment](reports/9aej/README.md) is kept separately for reproducibility. The solver at the start of the catalyst follow-up matches [186746de](https://github.com/LifeWorks/GROOVE/commit/186746de8e4349bf0f4cbd02d4e4da4ab1ffb1bc).

## 0.2.0 release

The [distributed packages](releases/v0.2.0.md) use the accepted solver at `eccdb633`. The `v0.2.0` tag includes the subsequent audit, timing and documentation updates.

The [1.4 compatibility register](UPSTREAM_TRACKING.tsv) and [source inventory](reports/9acl/README.md)
use pinned revisions. From a full clone, check the inventory with
`python3 -B rust/tools/upstream.py --check-git` after fetching the
[upstream history](UPSTREAM.md). With only the committed reports use
`python3 -B rust/tools/upstream.py --check`.

Verify the recorded [13 checks and numerical controls](reports/9adw/README.md),
[package results](reports/9adx/README.md) and [corrected timings](reports/9adz/README.md)
without launching new simulations.

```bash
python3 -B rust/reports/9adw/check.py
python3 -B rust/reports/9adx/check.py
python3 -B rust/reports/9adz/check.py
```

Use the [queue selection rules](#queue-selection) and one immutable revision
for the candidate. The [driver](pbs/upstream_cases.pbs) exports fresh trees
under `target/pbs/<job>.bcm11`. Its `candidate` mode runs the
[13 named checks](tools/upstream_cases/candidate.py), including both
MPI modes and a four-runner comparison of the same catalyst input.
The archive controls use [the pinned 11 models](reports/9acr/README.md).
The `planar_values` mode loads [the independent reference tables](reports/9adm/README.md).
In `cpu_review`, set `MEASURE=1` for a warmup and three measurements per
supported combination. Preserve the [pilot](reports/9adp/README.md),
[profile](reports/9adq/README.md) and [paired optimization comparison](reports/9adr/README.md).
For the corrected comparison use the [376277 command](reports/9adz/README.md#recheck)
with the fixed timer and `REPLAY=376274,PILOT=376250` if the original jobs
are available. Earlier timings may include a polling delay (#635).
Use separate PBS jobs for installation and package verification. Keep
the original acceptance evidence below for the earlier scope.

Run commands from the repository root. The default suite needs Rust, the repository's sample inputs and the small reference text files under rust/tests/fixtures. It runs without GSL, Python, network access, a C++ build or retained PBS output.

## Frozen 7a1c86ea candidate

See the [registered plan and results](reports/9va/README.md),
[distributed stage evidence](reports/9aca/README.md) and
[serial measurements](reports/9abm/README.md). The links include the
exact Git-only replay commands, original PBS commands and the required
exit codes. Use the following lightweight checks from a clone with
the candidate history.

```bash
python3 -B rust/reports/9va/inputs.py | diff -u rust/reports/9va/inputs.tsv -
python3 -B rust/tools/round_review.py 9va --check
python3 -B rust/tools/round_review.py 9va --ledger
python3 -B rust/tools/round_priorities.py 9va --check
python3 -B rust/reports/9aca/verify.py
python3 -B rust/reports/9acd/check.py
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
```

The strict replay 374461 exits 1 with 43 changed tables in 35 slots.
The [second review](reports/9acb/README.md) compares the explanations
against original and observed data and must return zero. Retain all
[26 nonzero results](reports/9va/nonzero.tsv), including the original
P11 interval. Consult [the independent analysis](reports/9ww/README.md)
before interpreting that result.

Run the affected tests after changes and targeted regressions at module
completion. Schedule another common round only after material changes
across modules or a new acceptance milestone. Use [queue selection](#queue-selection)
and keep job output under `target/pbs-logs/` and `target/pbs/`.
Earlier candidate sections retain their original revisions and verdicts.

## Focused restart checks

[9abg](reports/9abg/README.md) checks current serial fragments with `rust/pbs/restart_fragments.pbs` and the archived executable from 316507. [9abh](reports/9abh/README.md) covers the historical MPI endpoint with `rust/pbs/mpi_entry.pbs`, 348523 and the two rates in the 9ou archive. Set `REVISION` to the tested commit, `DRIVER` to the recorded driver and select a free queue before submission. For the standalone MPI endpoint test use `FOCUS=standalone,MODULE=1,CASE=inclusive_mpi_cut_preserves_the_declared_period_and_default_serial_prefix` with `rust/pbs/parity_focus.pbs`. The [MPI commands](mpi/LEGACY_ENTRY.md) show the paired file names and release scope.

[9wm](reports/9wm/README.md) compares inputless restart and rate editing
against serial C++ on a shared node. [9wt](reports/9wt/README.md)
covers the held surface and [9wu](reports/9wu/README.md) inventories
existing archives at their saved iteration. A successful inventory
command only means every outcome was recorded. The TSV gives each
actual exit and diagnostic. [9wv](reports/9wv/README.md) runs the
standalone tests and clippy without generating a new inventory.

With `Q` selected below and `REV` fixed to a committed solver, choose
the affected job only. `VERIFY=2` skips the inventory. The local
[issue reference index](reports/9wq/README.md) is for documentation
review and does not run simulations or close issues.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$REV",VERIFY=2 rust/pbs/archive_inventory.pbs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$REV",FOCUS=surface_add,CASE=zero_capture_can_hold_then_release_then_reopen_four_sites,MODULE=1 rust/pbs/parity_focus.pbs
```

## Queue selection

For each new submission check all six preferred queues, including when
repeating older examples with a queue name already filled in.

```bash
qstat -Q zeke maggard rose craven capybara kevlishvili
pbsnodes -av -F json
```

Read the script's resource and placement directives. Only use an enabled,
started queue with enough eligible nodes. Check the backlog and compare
the available CPU slots on those nodes to their capacity. Set Q to the
less busy queue. For a two-host run, count distinct eligible hosts.
Keep the job ID including the server suffix and check the final line of
`target/pbs/JOB/job.log` before using any results.

[First-round](reports/9ga/scheduling/decisions.tsv) and
[second-round](reports/9gb/scheduling/decisions.tsv) scheduling records
include available nodes, CPU slots, the eligible pool, waiting and
running jobs. For each script we filtered by the requested CPU and
per-node resource allocations. A queue had to supply the requested
number of hosts. Among eligible queues compare the number waiting,
then the free fraction, free CPUs, available nodes and running count.
The single zeke node had prior job start failures without a later
successful use at the time of this review. Recheck its status before
future submissions. The initial 318394, 318396 and 318398 records have
the assigned queue and receipt only. Per-queue measurements for these
three submissions cannot be reconstructed.

```bash
python3 -B rust/tools/check_scheduling.py 9ga
python3 -B rust/tools/check_scheduling.py 9gb
```

## P0 serial chain controls

Run the release builds, comparisons and performance work through PBS.
From the root, submit the following jobs in order. Wait for a final
`exit=0` in each prerequisite's `target/pbs/JOB/job.log`. Use the original
serial reference build as SOURCE_JOB and the extracted package as SERIAL_PACKAGE.

```bash
rev=$(git rev-parse HEAD)
qsub -v REVISION="$rev" rust/pbs/serial_offline.pbs
qsub -v REVISION="$rev",INCLUDE_MPI=0 rust/pbs/package.pbs
qsub -v SOURCE_JOB="$source",SERIAL_PACKAGE="$package" rust/pbs/serial_growth.pbs
qsub -v GROWTH_JOB="$growth" rust/pbs/serial_growth_replay.pbs
qsub -v GROWTH_JOB="$growth",BUILD_JOB="$replay" rust/pbs/serial_growth_exchange.pbs
qsub -v BUILD_JOB="$replay" rust/pbs/serial_growth_precision.pbs
```

Use `source`, `package`, `growth` and `replay` for the corresponding full job IDs.
The offline check uses an empty Cargo home, a clean archive and a fresh
target directory. It compares the resumed snapshot and joined counts.
The growth fixture has 48 particles, 200 updates and seeds 1, 17 and 123.
The package job supplies the baseline executable. Replay freezes the
working sources, reuses the independent C++ files and compares step-97
continuation to uninterrupted Rust. Both growth jobs report retained
contact weights separately at absolute tolerance 1e-12. Inspect
`weight_errors` and `max_error` even if the trajectory comparison passed.
Consumed contacts can be absent from a Rust export.

Exchange compares the first import and three continuations from every
C++ checkpoint. The three paths use direct import, native reload and
serial re-export followed by import. Step 200 is an identity check.
Each path checks XYZ rows, the final bound-pair row and RNG bytes. The
three resulting native snapshots must be identical. For a failed
proposal at step 165, `serial_growth_draws.pbs` takes SOURCE_JOB, GROWTH_JOB
and BUILD_JOB and emits `cpp.txt` and `rust.txt` from private instrumented
copies. The small regression test `serial_growth_survives_native_and_serial_reload`
uses stock checkpoint pairs at 1/87, 17/12 and 123/164 and the following
steps. The checkpoint pairs are stored under `tests/fixtures/serial_assembly/growth*`.

For each C++ weight difference above 1e-12, the precision job independently
evaluates the radial density equations with 70-digit Decimal arithmetic.
It uses the previous Rust checkpoint weight, distances and diffusivities
rounded to the actual binary64 inputs. The model parameters and asymptotic
series bounds are specific to the growth fixture. Each local update must
agree with this reference to 1e-12 absolute. The job also splits the native
trajectory at every step and compares the last snapshot to the full run.
This checks numerical evaluation at common inputs. The trajectory comparison
still measures differences between the original C++ and Rust positions.

## Optional Rayon runner

Prepare the [optional cache](rayon/README.md) before submitting
`qsub rust/pbs/rayon.pbs`. The job archives HEAD or the specified full
REVISION. It builds both modes offline and compares complete output
directories for 23 primary models, fixed links and chain growth. It
checks 1, 2 and 4 workers and passes step-4 checkpoints from serial to
one worker, then two, then four and back to serial. The separate
`serial_offline.pbs` check must pass with an empty registry.

The serial library tests use a reverse-order executor to compare
unsorted grid emissions against the streaming grid, including duplicates,
exact boundaries and extreme cell coordinates. They check the first
failure by input order, empty slices and the native snapshots after
independent motion. The PBS test is required for real worker concurrency.
Compare the complete results.tsv against the P1 baseline after P2.

## PBS reproducibility and scaling

Submit `qsub rust/pbs/thread_build.pbs` with the same solver sources as
the successful `rayon.pbs` job. Then use the full job IDs in
`qsub -v RAYON_JOB=$rayon,BUILD_JOB=$build rust/pbs/threads.pbs`.
This requests 64 CPUs on one node and checks the process affinity.
A different rank or worker budget requires a matching PBS allocation.

The first phase checks 1, 2, 4, 8, 16, 32 and 64 threads on the growth
case and a 65,536-particle box. Each mode reads the preceding mode's
snapshot. The final snapshot is read back in serial. The second phase
uses the same library with no runtime and with private pools. It times
eight independent steps and a 40 nm contact query separately. One warm-up
block and five timed blocks run in each process. The report includes
median seconds, serial-relative speedup, efficiency and process peak RSS
in KiB. Pair ordering, binary64 distances and final snapshots must match.
Inspect `timings.tsv`, `results.tsv`, `restarts.tsv`, `cpu.txt` and
`digests.sha256`. RSS includes setup and output. Timings exclude both.
The example is a single workload on a single node. Its scaling does
not predict end-to-end speedups for interacting models.

For a smaller pilot pass both a matching allocation and a cap, for example
`qsub -l select=1:ncpus=16:mem=10gb -v RAYON_JOB=$rayon,BUILD_JOB=$build,MAX_THREADS=16 rust/pbs/threads.pbs`.
Only compare speedups against the serial measurement from that same job.
A dependent check can rehash the raw pair streams and collect a portable
directory even when logged out. For a 64-CPU run with full job ID in
`threads`, submit
`qsub -W depend=afterok:$threads -v THREAD_JOB=$threads,MAX_THREADS=64 rust/pbs/thread_results.pbs`.
Use the matching MAX_THREADS on a pilot run.

To verify a parallel source archive from a clean Cargo home, submit
`qsub rust/pbs/thread_package.pbs`. It first uses the prepared cache to
vendor the locked crates, then unpacks the archive and builds every
runner with registry access disabled. It compares the four output
directories before finalizing the archive and its SHA-256 checksum.

## MPI and Rayon together

Submit `qsub -o target/pbs-logs/ -q "$Q" -v GROOVE_OPENMPI=5 rust/pbs/hybrid.pbs` from the repository root. This uses
Open MPI 5 and the same cached crates as the Rayon runner. Use `GROOVE_OPENMPI=4` for Open MPI 4. The script
runs Clippy and transport tests, then compares the serial directories
against replicated, routed and resident runs. It switches rank and thread
counts on restart and ends each case in pure MPI. The 48-particle case
splits just before the rejected proposal at step 165.

Once that job has ended successfully, set `hybrid` to its full job ID.
Use `qsub -v HYBRID_JOB=$hybrid rust/pbs/hybrid_nodes.pbs` for a
two-node comparison. The job checks that PBS allocated distinct hosts
and that MPI placed one rank on each. The separate command
`qsub -v HYBRID_JOB=$hybrid rust/pbs/hybrid_scale.pbs` times 48 steps
of 65,536 independent particles with four CPUs. It rotates the order
of 1×4, 2×2 and 4×1 runs across three repeats, includes launch and output
and checks every result against the serial directory. Inspect MPI
binding logs before interpreting wall time.

## Quick checks

Run these from the repository root on a development machine or in a PBS allocation on Kodiak.

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -j 1 -- -D warnings
cargo test --locked --offline -j 1 -- --test-threads=1
RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline --no-deps -j 1
```

The Rust workflow also runs these checks. Multi-seed, population and long-running tests are ignored by default. For the full release suite, [choose a queue](#queue-selection), create `target/pbs-logs` and use `qsub -q "$Q" -o target/pbs-logs/ rust/pbs/validation.pbs`. The job copies the Rust sources, fixtures and input models into its own source directory. It writes manifest.sha256 and verifies the files again after testing. To compare a checkout with the tested files, run `sha256sum --check --quiet target/pbs/JOBID/manifest.sha256` from the repository root. See [the PBS instructions](README.md#pbs-on-this-cluster) for output paths and status checks.

## What the tests establish

| Scope | Acceptance |
| --- | --- |
| Random stream and math | MT19937 reference words including draw 10,000, GSL zero-seed convention, zero diffusion preserving RNG cursor, rotation and inverse, signed wall crossings. |
| Distribution smoke tests | Fixed seed, 4,096 displacement samples, mean squared displacement within 0.4 of 6. Poisson means 3 and 70 over 4,096 draws and binomial means for 40 trials over 2,048 draws within six standard errors. |
| Model | Mixed case, scientific notation, CRLF, default and explicit states, duplicates, invalid numbers, bad references, missing templates, unsupported rules. Read all 23 non-backup validation inputs structurally. |
| Dynamics | Frozen axes, rigid length within 0.000002 nm after XYZ rounding and confinement over 40 frames. Saturating state change, zero rates, empty populations and one-frame segments. |
| CLI and files | Invalid flags fail before output, existing segments survive, centered COM input and shifted PDB output, sampling intervals and native restart via executable. |
| Restart | Same input and seed. Split at 17, restore, compare final state at 39 byte for byte and compare the output suffix from 20. Reject truncation, changed templates and foreign formats. Test a separate C++ import and continuation. |
| Golden outputs | For each of two cases, compare all CSV bytes, five trajectory frames including every coordinate, initial XYZ, PSF, complex histogram and monomer table. |
| Fixed links | Check every subset of a four-member ring against transitive closure. Test reciprocal edges, parallel links, splits, invalid edits, slot reuse, compaction, histogram, PDB and PSF membership, CLI and byte-exact segmented continuation. |
| Geometry | Compare 27 values to the serial C++ functions within 1e-13. Verify that a rejected rotation moves no member. Check all intra-group distances within 0.000004 nm after XYZ rounding in 24 frames. |
| Spatial index | Compare full pair sets to exhaustive search on 128 seeded positions in both traversal orders, five cutoffs, negative cells, duplicate sites, extreme coordinates and exact boundaries. Check strict overlap versus inclusive contacts and exclude internal pairs. |
| Snapshot migration | Load a frozen v1 file made before the v2 change. Compare continued output with a fresh seed-123 run. Reject invalid IDs, graph counts and endpoints even when the body checksum is recomputed. |
| Radial probability | Verify 224 pairs of C++ scalar values, independent numerical integration, near-contact cancellation, scale invariance, density tolerance, survival and reentry. |
| Reversible point pairs | Compare 33 seeded frames and count rows, restart all three traces, reject corrupt histories and geometry, test unequal diffusivities, competing partners, crowded boxes, invalid inputs and rollback on an invalid weighted probability. |
| Serial competition | Eight 10-step traces compare counts, XYZ frames and RNG cursor per step. Split at steps 1 and 5. Verify a surviving encounter alongside a bond and a bond list in reverse ID order. |
| Population traces | Six complete C++ cases covering 111 frames. Check ordered XYZ, counts, all available RNG cursors and two restart boundaries. The 2,000-point case runs in PBS. |
| Placement | Test ordered relocation, fixed partial coordinates, the 50-pass limit, and separation in a thin box where the reference misses a pair. |
| Binomial sampling | Compare 704 seeded values and 11 subsequent random words against GSL across the inversion and BTPE branches. |
| Paired comparison | In PBS only, check 24 seeds for 500 steps each. Require exact initial and final XYZ, sampled counts, monomer/dimer tables and histograms after normalization. |
| Ensemble | In PBS only, 128 seeds from 1 through 128, 200 steps per case. Both analytical means must be within six standard errors. |

### Reference provenance

The serial executable comes from 8159fc9 with GCC 11.5.0, GSL 2.6 and `make -j2 serial CFLAGS=-O0`. The PBS script builds in a separate directory with read-only use of repository sources. It copies templates from sample_inputs/VALIDATE_SUITE and shortens the two inputs to nItr 40, timeWrite 5, trajWrite 10. Seed 123 produces iterations 0 through 39. A separate one-particle variant of unimolecular_reverse supplies the textual C++ import fixture. The first reference job predates the addition of that variant to the script. It was generated separately with the same executable, seed and settings.

To deliberately refresh fixtures, submit `qsub rust/pbs/reference.pbs`. Wait for exit=0, inspect the compiler log and each reference.log for warnings, then run `python3 rust/pbs/extract.py target/pbs/JOBID` with the actual job ID. This rewrites the fixture files. Review every change against the source revision before accepting it. Never regenerate fixtures from Rust output. The extractor normalizes trailing whitespace in inputs and the C++ import fixture. It preserves the first two cases' count data and hashed output bytes. The point-pair extractor checks and removes one repeated final record as described below.

- Each frames.txt row stores iteration, declared C++ row count, actual row count and the 64-bit FNV-1a digest of coordinate rows including newlines. The Python extractor and Rust tests compute the hash separately. outputs.txt contains filename and digest for each additional reference output.
- In create_destroy at 39 the C++ header says 274 while the file contains 270 rows for 135 live particles. Rust emits 270. The extractor allows only that specific discrepancy. The tests also check the header Rust actually writes.
- Numeric equality on other architectures and compilers is unverified. For a hash failure compare the specific raw C++ and Rust frames at the same iteration. Check ordering, rounding, units and RNG consumption before changing a tolerance. The short unimolecular reference happens to contain no transitions. Separate deterministic and ensemble tests exercise real state changes.

### Fixed-group references

The probe in `rust/pbs/rigid_reference.cpp` links the original serial object files. It calls `Complex::update_properties` and `Complex::propagate` for two particles with different masses, anisotropic diffusion and a prescribed translation and rotation. The final two rows exercise the C++ threshold that sets values below 1e-50 to zero. The probe checks a single unconstrained move away from walls. The tests for reflection and graph editing use separate geometric and structural invariants.

New reference jobs run this probe automatically. For an existing serial reference build at the same source revision, run the following from the repository root after substituting the job ID. This only compiles the small test driver and links existing object files.

```bash
root=$PWD
(cd target/pbs/JOBID && bash "$root/rust/pbs/rigid_reference.sh")
cmp target/pbs/JOBID/rigid.txt rust/tests/fixtures/rigid/cpp-motion.txt
```

The v1 checkpoint is the original output of the prior Rust executable for the whitespace-normalized create_destroy short.inp, iteration 0 and seed 123. Keep its exact bytes, including the space at the end of the RNG line. The C++ extractor does not regenerate it.

### Reversible point-pair references

The checked-in short.inp reduces the rev_3D input to one A and one R for iterations 0–10. The COM records in contact.txt use centered PDB columns. The fixtures were produced by `rust/pbs/pair_reference.sh` using the executable and object files from reference job 311146.bcm11. New reference jobs invoke it automatically. To reuse an older build, run the helper once in its job directory using an absolute script path. It creates three new pair-* directories and stops if they already exist. Run extract.py from the repository root after inspecting all three logs.

- `pair_reference.cpp` calls passocF and pirr_pfree_ratio_psF with eight parameter sets, seven starting positions and four ending positions. Each line of cpp-kernels.txt contains relative D, dt, sigma, intrinsic rate, previous distance, current distance, association probability and density ratio. The reference ratio uses survival equal to one minus the reference probability and an absolute density threshold of 1e-10.
- The usual error limit is `1e-14 + 5e-11 abs(reference)`. For the two ratios with rate 2000, current distance 0.5 and previous distance below 0.50001 the C++ subtraction loses precision. The relative errors against an independent 70-digit calculation are 5.20e-11 and 5.73e-11. These two rows must agree with C++ within 6e-11 relative and with the independent values within 2e-17 absolute. Reproduce them with `python3 rust/pbs/check_pair_precision.py`. A separate Rust test integrates the Gaussian difference with 8,192 subintervals, avoiding both special functions and the C++ code.
- `ordinary` uses the original rates and initial distance 2 nm. `cycle` uses onRate3Dka 1e7 and offRatekb 1e9 for alternating states. `bound` uses onRate3Dka 1e7 and offRatekb 0 with initial distance 2.1 nm. Seed 123 fixes the random stream. C++ emits iteration 10 twice. The extractor checks that the duplicates are identical and removes the final duplicate for both counts and XYZ. Every remaining byte must match. The split at iteration 3 exercises a surviving free encounter and two bound states.
- A three-particle case enforces one partner per site. A dense eight-point test checks all unlike free pairs after each step and validates confinement by reloading each snapshot. These are invariants. They do not establish general C++ collision or event-order parity.

### Serial ordering and overlap retries

The original executable discovers candidates by iterating subvolumes, then same-cell particles and 13 forward neighbors. It visits particles in slot order to select events and generate displacements. `serial_order.rs` reconstructs the visit key without allocating a dense grid. The original C++ sweep redraws three Gaussian rotation components even when rotational diffusion is zero. The ordinary proposal skips these draws. A rejected proposal can therefore affect the next particle's random stream.

Run `qsub rust/pbs/reference.pbs` for a fresh build, short reference traces and the longer comparison. The helper `sweep_reference.py` uses the pair templates, cases.txt and centered COM records under tests/fixtures/sweep. Each case specifies its name, seed, two populations and two rates. The macro case uses the macro field names. The C++ probe alone adds RNGwrite and a checkpoint every step. Each trace row holds the iteration, MT19937 cursor, copy-number row and FNV-1a digest of the full XYZ frame. The cursor reader checks the reference host's 5,000-byte GSL state layout, with 624 eight-byte words followed by the cursor. The tests use only text records.

| Case | What it distinguishes |
| --- | --- |
| competition | Cross-cell ordering selects site 2 ahead of site 1 even with the same first-step RNG cursor of 33. |
| wall | A reflected proposal overlaps. The first corrected cursor is 56. The earlier implementation stopped at 44. |
| mixed | A dimer and a surviving encounter coexist. On step 2 the dimer draws before the next free particle. |
| blocked | A third point tries to move into a newly formed pair. Only the mobile point is redrawn. |
| release | A point lies within sigma of a bound endpoint at step 2. On step 3 the dimer releases and the third point moves out. |
| dual | Two dissociations in one step exercise selection without replacement and zero-probability partner visits. |
| partial | Staggered dissociations leave the older bond first. The saved order at step 5 is 1 then 0. |
| macro | The example onRate3DMacro 300 and offRateMacro 50 yields intrinsic rates 987.4964590634643 and 99.11414829515753 in C++ restart.dat. |

For distinct 3D points, the original parser divides the macro on-rate by 0.602214076 to obtain K, then computes `ka = 1 / (1/K - 1/(4 π sigma D))`. It converts the off-rate with `kb = offRateMacro ka 0.602214706 / onRate3DMacro`. The two constants intentionally follow the different literals in the source. At on-rates up to 1e-15, ka is zero and kb equals the macro off-rate. Rust rejects a singular or super-diffusive conversion. The C++ parser can substitute the largest double in the super-diffusive case.

Two additional invariant tests cover unresolved conflicts. A very narrow box forces ten rounds of retries per mobile point, consuming 30 displacement and rotation vectors before rollback. Two intersecting dimers releasing simultaneously would leave overlapping frozen points, so the affected bonds are restored in the original order.

### Population and symmetric pair references

Use a successful serial build from `reference.pbs` at the same C++ revision. The following example uses the original build on this cluster. Substitute its successor if the job directory has been cleaned. Run the extraction command only when deliberately refreshing fixtures. It overwrites the files in `rust/tests/fixtures/population`.

```bash
job=$(qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/population.pbs)
qstat "$job"
# After completion, inspect the summary, exit status and diagnostics.
tail -10 "target/pbs/$job/job.log"
grep -iE 'warning|error' "target/pbs/$job"/*/cpp.log
# Optional refresh after review.
python3 -B rust/pbs/extract_population.py "target/pbs/$job"
git diff -- rust/tests/fixtures/population
qsub rust/pbs/validation.pbs
```

The population job builds Rust in release mode and a small GSL driver on one compute CPU. It records the reference binary hash and compares each printed XYZ frame and count row, including the starting positions. It verifies the repeated C++ endpoint before removing it. The C++ input alone enables RNGwrite and per-step checkpoints. The job compares the final cursor. The Rust regression test also checks every intermediate cursor against the extracted C++ trace. Each line holds step, cursor (a dash at step zero), count row and 64-bit FNV-1a digest of the complete XYZ frame including headers and line endings. Cursor extraction uses the same GSL layout as the serial ordering fixtures. The extractor only takes expected values from the reference.

| Case | Seed | Steps | Expected last cursor | What to check |
| --- | ---: | ---: | ---: | --- |
| population | 123 | 25 | 297 | Original rev_3D population, box and rates. Write every step. End with 997 free points of each type and 3 dimers. |
| crowded | 123 | 25 | 510 | 16 of each type in a 10 nm cube. The C++ log must report initial overlaps. Update the placement grid after every draw. |
| many | 123 | 25 | 413 | 40 isolated pairs at 2.002 nm. At step 2 release 19. The final population contains 25 dimers. |
| identical | 123 | 10 | 182 | Same site on two identical particles. Intrinsic rate 494.095 yields effective rate 988.19. |
| identical_macro | 1 | 10 | 93 | Macro rates 150 and 50. The C++ restart reports intrinsic rates about 493.7482295317321 and 99.11414829515753. |
| identical_compete | 123 | 10 | 181 | Three identical points. The first bond joins IDs 0 and 2. |

For identical sites check the original macro on-rate against the 1e-15 zero threshold, then use twice its value in both conversion formulas above. This gives the effective radial rate and the unscaled release rate. Count a bound pair once. Require free + 2 × bound = N and compare the monomer and dimer table with the graph. Restore snapshots at step 1 and halfway through each run. Compare the resulting final snapshot byte for byte with uninterrupted execution.

In the earlier solver, crowded placement first differed at step 0, ID 17, despite matching RNG cursors. In the 40-pair case, independent Bernoulli trials released 21 at step 2. The BTPE sampler matches GSL here. An additional position difference after release appeared at step 8, ID 28. The first endpoint now follows the small x displacement in `break_interaction.cpp`. The GSL driver resets MT19937 to seed 123 for each of 11 parameter pairs, records 64 binomial samples and one following word, and covers n from 28 to 10,000,000. The Rust comparison includes reflection above p = 0.5 and the transition at n min(p, 1-p) = 14. These fixed streams do not guarantee agreement for every possible input.

**Known difference in the seventh case.** For 16 points per type in a 60 × 60 × 5 nm box, the serial reference uses four z layers. A neighbor-only search can miss points within radial range. Seed 123 agrees at initialization and diverges at step 1, ID 0. At step 2 the C++ count shows no bonds, yet IDs 7 and 31 are about 1.544757 nm apart with sigma 2 nm. Preserve the common initial frame and those C++ positions. Check the Rust free-pair distances, counts and split-run equivalence at every run. Exclude this case from the 111 matched frames. The population job reports divergence and requires a matching initial frame and the reference overlap.

### Ensemble calculations

The ensemble test changes the two state-change rates to 200000 and 100000 per second so both directions are sampled. With step probabilities a and b and all particles starting in the first state, the expected second-state fraction after k steps is `p = a/(a+b) * (1-(1-a-b)^k)`. The standard error is `sqrt(p*(1-p)/(128*108))`. Each run must retain exactly 108 particles.

The source and removal test starts with zero particles of the counted type. Per-step survival is `s = exp(-0.0005)` and mean arrivals are 3.011. Removal precedes arrival. The expected count is `m = 3.011 * (1-s^200)/(1-s)`. The standard error is `sqrt(m/128)`. The fixed spectator particle is excluded. This verifies the native distributions, without testing long-run C++ agreement. No production-scale benchmark or MPI validation is implied.

The second PBS test checks rigid translation across seeds 1 through 8,192. Two equal particles with D = 2 nm²/µs, no rotation and 0.25 µs steps give D = 1 nm²/µs for their component. Starting at the box center, its expected squared displacement after one step is 1.5 nm². The acceptance interval is six standard errors on each side, with standard error `sqrt(1.5 / 8192)`. Each trial also verifies that the relative displacement is unchanged within 1e-12 nm.


The point-pair ensemble runs separately for distinct types and identical sites, each starting at contact with seeds 1 through 8,192. First-step binding uses the C++ reference probability 0.36819736011401283. The test sets the conditional release probability to 0.5 for the next step and counts only the previously bound sample. Both measured fractions must lie within six standard errors, `6 sqrt(p (1-p) / n)`, using the sample size of the corresponding trial. The release test exercises event selection independently of the input rate conversion.

The population check runs the unmodified rev_3D input with seed 123 for 25 steps. It verifies population and component counts and requires an identical final snapshot after restoring at step 10. This is a short continuation check. It does not test equilibrium or the full 700,000-iteration duration.


### Longer matched runs

`reference.pbs` runs `compare_pairs.py` after the C++ and Rust builds. Each engine runs once for each seed 1–24 in alternating order, with 32 points per type, 500 steps, a 100 nm cube, 0.1 µs steps, intrinsic on-rate 988.19 and off-rate 20000. The script checks conservation at all 51 samples per seed, records the first count difference and compares final paired differences against six standard errors. See comparison/results.csv and job.log. The timed processes include startup and output. C++ uses -O0 and Rust uses the release profile. The recorded times and peak RSS only describe these runs.

The extractor stores the exact input and C++-only digests in tests/fixtures/sweep. In order, paired-digests.txt contains seed, initial XYZ, final XYZ, copy-number table, monomer/dimer table and composition histogram. It verifies and removes the duplicated C++ endpoint. For histograms, sort rows within each time block because C++ iterates an unordered map. Preserve times, row multiplicities and whitespace. Run `validation.pbs` to verify Rust against all 120 digests without needing a C++ binary or a previous job directory. Keep both reference and validation logs when updating the baselines.

### Validation input inventory

Run `cargo test --locked --offline -j 1 --test serial validation_inventory` for a fast inventory check without initializing any populations. The test discovers non-backup .inp files under sample_inputs/VALIDATE_SUITE, sorts by relative path and compares both declaration counts and the first model validation result with [validation.tsv](tests/fixtures/inventory/validation.tsv). Missing and new paths fail the check. Review a changed diagnostic before updating its row. Use `ok` only after adding independent execution and restart tests. It indicates that the model compiles and makes no claim about running the requested duration.

All 23 validation inputs now pass model validation, including three explicit and two implicit membrane localization networks. See the separate secondary inventory for the rest of the repository.

### State-specific pairs

Run `cargo test --locked --offline -j 1 --test coupled -- --test-threads=1`. The six traces use seed 123 with 11 frames each. Compare the count header, printed count rows, ordered XYZ digests and all 60 available RNG cursors. Restore every frame including the initial frame and require the last snapshot to equal uninterrupted execution. Each step must preserve the two independently counted populations and the converted count cannot decrease. Check separately that changing the state on a bond or in a surviving encounter invalidates a snapshot even with its checksum recomputed.

The original short run has 117 particles and no binding in the sampled interval. Five controlled runs cover an encounter without binding, release with and without a state change, a mixture of eligible and ineligible states and simultaneous releases. A matching independent rule with rate zero consumes a draw at each free eligible site except during a release step. The two deterministic outcomes have RNG cursors 20 and 24 at step 2. The second case retains an eligible pair and visits both endpoints.

The separate PBS ensemble starts from a single bound pair. Check the original release probability at the supplied time step before setting it to 0.5 to measure both outcomes over 8,192 independent seeds. Keep the original conditional probability 0.75. Each estimate must lie within six binomial standard errors, using the actual release count for the conditional estimate.

To refresh the fixtures, submit `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/point_reference.pbs` with an available serial reference job ID. Inspect the final exit code and each cpp.log before using `python3 -B rust/pbs/extract_points.py target/pbs/JOBID`. The extractor writes the six shortened inputs, supplied coordinates and C++-only traces. Review their diff before committing.

### Competing single-site rules

The point reference job also processes the inputs and centered coordinates in tests/fixtures/network. Each declared type has one site at its center. Before writing any updated network trace, the extractor checks the input, coordinates and templates against the PBS run. The `coupled` integration target verifies the same frame, count, random-stream and restart criteria as above for 77 additional frames.

- `compete` and `reverse` exchange declaration order. The first bond is A with R in both runs. The output columns exchange positions.
- `dual` and `partial` distinguish the two radii and two independently sampled release populations. The first product partner in the second rule of `dual` has the higher particle ID.
- `history` preserves two simultaneous encounter records using different kernels. Each record must be restored using its endpoints and their states.
- `spectator` adds one nonreacting type. `self` combines a symmetric and a distinct-type rule. Check conservation by adding each product count back to each of its two original types, twice for a homodimer.
- Additional native cases distinguish two states of the same particle type and reject duplicate definitions even when the second one reverses the reactants.

### Changing populations in point models

Run `cargo test --locked --offline -j 1 --test turnover -- --test-threads=1` for short cases. For regeneration use `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/turnover.pbs`, substituting a successful reference build if necessary. After checking the logs and exit status, use `python3 -B rust/pbs/extract_turnover.py target/pbs/JOBID`. Expected data come exclusively from the C++ files. Check the diff for changes in inputs, counts, coordinates and cursors.

- Three 11-frame traces use the original six-type model and two controlled cases. They distinguish free and bound parents. Check the exact count table including the column order, ordered XYZ, all available cursors and restoration after every frame. The first ten steps of the original model exhibit no birth with seed 123.
- In PBS, use seeds 123, 1, 2 and 3 for 2,000 steps, writing every 100 steps. Check both original single-copy types across free and bound populations, derive the number of coordinate rows from all populations and compare each frame. The original may repeat the last sample or count empty slots in its XYZ header. Verify duplicates before dropping them and replace only the row count with the live count. Save the digest of the entire count file and trajectory for each seed. Compare the Rust snapshot at 2,000 with continuation from step 997.
- The native distribution test uses one free parent, initially zero children and independent birth and removal probabilities of 0.5 per step. An arrival survives to step 10 with unconditional probability `p = 0.5^i` for i from 1 through 10. Sum the probabilities for the mean and the terms `p (1-p)` for the variance. The mean over 4,096 seeds must be within six standard errors.
- The serial reference exited with SIGSEGV on the isolated removal and coupled removal probes. No expected values were taken from those probes. Native tests cover an empty population, deletion before a surviving bond and encounter, coupled loss of one endpoint, rejection of a retired history ID after checksum repair, and rollback on impossible child placement. Agreement after deletion, slot reuse or a full-duration clock run remains unverified.

### Association tables and checkpoint migration

The `coupled` integration target compares both association tables from seven serial C++ runs in the network fixtures. Check all bytes of the first segment through step 3 and of the continuation starting at step 3. Include samples with no events and the inverted product declaration order in reverse.inp. The bound-pair table orders columns by original template IDs. A single column combines the same types in distinct states. The count table orders products by declaration. Refresh the association references using `python3 -B rust/pbs/extract_events.py target/pbs/JOBID` after a successful point_reference.pbs run. The extractor verifies duplicated final samples and cross-checks cumulative totals.

Keep `tests/fixtures/events/partial-v3.txt` unchanged. It was written by the pre-v4 Rust solver for partial.inp with seed 123 and centered partial.txt coordinates at step 3. This input already has six cumulative associations at the boundary, three still bound. The v3 reader starts at origin 3 and reports only subsequent events. The migration test restarts again from v4 and checks the six-event offset, RNG words, particle state, links and history against the uninterrupted run. A separate test repairs the checksum after editing the origin and total to require rejection of impossible values.

### Explicit planar pairs

Run `cargo test -j1 --locked --offline --lib plane::tests` and `cargo test -j1 --locked --offline --test coupled plane:: -- --test-threads=1` for small cases. Use validation.pbs for the population trace and the 8,192-seed contact and conditional release test. Compare each frequency with six binomial standard errors using the measured sample size. The expected contact probability from independent mass integration is 0.59239687293. The ensemble overrides the release probability to 0.5.

The solver uses a dimensionless radial finite volume approximation, an 18-node inverse Laplace contour and Richardson extrapolation with grid spacings 1/100 and 1/200. Factorization gives the radial transition density without storing the full matrix. The free density uses an exponentially scaled Bessel function. The encounter grid has spacing sqrt(D dt)/50. The diagonals use the lower grid sample and off-diagonal values use four inverse-distance weights. An exact grid corner uses the sample itself.

The serial GSL reference grid contains 120 rows across three parameter sets. Compare absolute errors below 1e-9 for transition densities, 1e-10 for free normalization and 1.1e-5 for the direct association integral. The largest direct discrepancy is near 1.013e-5. Some direct tail values are slightly negative. Independently integrate the original unbound density over rings at 256, 512 and 1,024 subdivisions and subtract from unity. Require the two finest estimates to differ by less than 1e-8 and compare their Richardson refinement with Rust to within 1e-9 at all 24 initial distances. This tighter test protects accuracy where the direct C++ integral is noisy. These sampled bounds do not guarantee uniform accuracy across the supported range.

Rebuild fixtures with the same successful serial reference build and two single-core jobs. Wait for exit=0 in both logs before extraction.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/planar.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/planar_mass.pbs
python3 -B rust/pbs/extract_plane.py target/pbs/311578.bcm11 target/pbs/311579.bcm11
```

The example paths use the recorded jobs. Use the IDs returned by qsub when regenerating. Compare ordinary contact with seed 123 and alternating release with seed 1. The population uses seed 123 and the original 800 points of each type for ten steps. Check copy numbers, both event tables, ordered XYZ frame digests, RNG cursor, plane confinement, population conservation and exact continuation after every frame. The C++ duplicate last frame and count block are checked and removed.

### Explicit mixed dimensions

Submit `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/mixed.pbs`. Once the job succeeds, extract with `python3 -B rust/pbs/extract_plane.py target/pbs/311582.bcm11 --mixed` using the returned ID. Verify all five seed-123 traces using the same 11-frame criteria as for the plane. Four small cases exercise normal and oblique contraction, repeated release, and survival with the input rates. The 850 solution and 3,000 surface points first bind at iteration 10 of the population trace. Use validation.pbs for that test and the 8,192-seed frequency checks. The two endpoint orders have the same expected contraction. The analytic contact probability is 0.2153972040464824 using D = 40 + 4/3 and effective rate 484.82. Use six binomial standard errors for contact and conditional release. A rate convention mismatch, an off-plane membrane point or two same-dimension reactants in a mixed model must fail validation.

### Bulk association rotations

Submit `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/angles.pbs`. After exit=0, compare the job's angles.txt with tests/fixtures/angles.txt. The recorded probe is `311588.bcm11`. The probe calls the original rotation functions on two rigid bodies at fixed initial separation. For each of five settings it emits six stages, starting with the initial pose and then theta1, theta2, omega, phi1 and phi2. Each stage contains both centers and two sites per molecule. Missing rotations repeat the prior pose. Test equal and unequal rotational mobilities, translational fallback, an omitted phi and a collinear target using normals.

Use `cargo test -j1 --locked --offline --lib angles::` for the 180 coordinate comparisons (Euclidean error below 2e-8 nm), independent final angles, coordinate frame covariance, rigid geometry and rollback. The original bulk path measures the combined mass center after rotation without imposing an additional translation. The surface correction is separate. Use `cargo test -j1 --locked --offline --test complexes oriented_components` to exercise the public API with a v2 snapshot and 60-step continuation. Require exact snapshots after each step and a squared site-distance error below 1e-12 nm².

### Dynamic two-site assembly

Use `cargo test -j1 --locked --offline --test assembly` and `cargo test -j1 --locked --offline --test coupled assembly::` for small cases. Invalid parameters, distorted geometry, altered counters, equal endpoints and changed diffusion must be rejected even after recomputing a checksum. Two surviving orders between the same particles must remain distinct. Check cancellation by both separation and displacement limits. Test CLI split-run equivalence and compare every frame with the serial reference.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sites.pbs
python3 -B rust/pbs/extract_sites.py target/pbs/311598.bcm11
qsub -v SOURCE_JOB=311598.bcm11 rust/pbs/compare_sites.pbs
qsub rust/pbs/validation.pbs
```

Substitute the new successful reference job ID before extracting or comparing. The comparison job writes diagnostic diffs of raw XYZ, counts and events. A single repeated final C++ frame, row and event block are expected. The validation job checks the normalized data. The two molecules in a contact probe are positioned from the initial orientations of a separate free run. Site ordering depends on serial cell traversal and the order of earlier releases. Test both homoTrimer and hexamer with free motion, binding, repeated release and the full 1,000-body population. For the three unmodified inputs, run through step ten, restore from five and require the same final snapshot. For ring closure with two parallel site pairs, compare 4,096 trials with `1 - exp(-3.01)` to within six binomial standard errors. Check cancellation and acceptance of loop release separately.

### Distinct-type trimers and transition matrices

Run these commands from the repository root. Replace job IDs with the successful jobs from this checkout.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/trimers.pbs
python3 -B rust/pbs/extract_trimers.py target/pbs/311604.bcm11
qsub -v SOURCE_JOB=311604.bcm11 rust/pbs/compare_trimers.pbs
qsub rust/pbs/validation.pbs
```

The C++ run provides 12 traces with seed 123. The free, contact and release probes each contain one of each type. Only the intrinsic contact probes force rapid binding. The other two variants retain their original forward rates. The population runs have 999, 300 and 300 particles. Remove the repeated terminal C++ records only after checking that they agree. Hash all 189 lines per transition frame including spaces. Check ordered XYZ, noninitial MT19937 cursors, copy numbers, the six site balances, pair and event tables and a native restore after each frame. The macro population has two merges in step 6. A second event within a step must undo the diagonal stay already counted for that component. Corrupt matrix counts, event times, component clocks and lifetimes with a recomputed checksum to test validation independently of the checksum.

The full candidate search matches the short intrinsic population. In the two 118.41 nm boxes the serial grid has four z layers of width 29.6025 nm. After step one two centers lie two layers apart, yet the relevant sites are within the encounter range. Including this encounter changes the random stream from step two. The population replay tests for those boxes use the explicit serial neighborhood. For a direct comparison remove `--serial-neighbors` from the diagnostic script. The validation job separately runs all three original inputs with the default search and compares step 10 with a continuation from step 5. No long-duration agreement is implied.

### Single-type seven-site assembly

Submit `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/branches.pbs` with a completed serial reference build. Once successful, use `python3 -B rust/pbs/extract_branches.py target/pbs/311612.bcm11` with the returned ID. Three free probes, symmetric and distinct binding, repeated release and three 100-particle inputs give 99 frames. Compare all eight coordinates per particle, seven free and seven bound columns, the shared leg count, event and pair tables and random cursor after each step. Each symmetric product consumes two copies of its site. Spectator and zero-rate sites stay free. Require exact v7 continuation and reject invalid ranks and distorted spectator coordinates even with a corrected checksum. Run all three original inputs to step ten, comparing a continuation from five. The population tests and original model checks run through validation.pbs.

### Implicit plane and bulk surface kernels

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/surface.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/implicit.pbs
cmp target/pbs/311617.bcm11/surface.txt rust/tests/fixtures/surface.txt
python3 -B rust/pbs/extract_implicit.py target/pbs/311620.bcm11
cargo test --locked --offline -j1 --test surface -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Replace each PBS ID with its successful equivalent. The 72 rows cover three relative diffusion constants, four intrinsic rates and six distances. Compare integrated capture area, escape probability and both compartment directions. At zero gap the inward and outward calculations use different contact positions. The absolute tolerances are 1e-10 for ordinary cases and 1e-9 at the highest rate, where the reference uses an asymptotic approximation. Independently integrate the 3D pair probability times 2πr over rings on the plane. Test the large-radius limit and approach to the sphere center.

The implicit plane traces cover free diffusion, reflection, stable binding, release and the original 200-particle population. Check the 11 frames in each case, the six-digit coordinate strings, both event files, free and bound counts, the random cursor and a v8 round trip after every step. Run the untouched input to step 10 and compare a continuation from 5. The single-capacity test places two particles near the plane and checks that simultaneous encounters cannot consume more sites than exist.

### Spherical surface

Use `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sphere.pbs` with the serial reference build and `python3 -B rust/pbs/extract_implicit.py target/pbs/311622.bcm11 --sphere` after success. To inspect the full 500-particle trajectory, submit `qsub -v SOURCE_JOB=311622.bcm11 rust/pbs/compare_sphere.pbs`. Replace IDs when repeating the procedure. Exact comparisons use the normalized traces in validation.pbs.

Test interior motion, near-wall motion, persistent binding and release with a single soluble particle. Check all 55 frames including the population trace, conservation, event tables, the post-initial random cursor and v8 restoration. Exercise both poles and zero translation separately, and require the reflected site to remain inside the effective boundary after jumps spanning several diameters. An input point inside the bounding cube but outside the sphere must fail before creating output. Reject inconsistent bound-state directions, invalid capacity, malformed coordinates and incompatible angle constraints.

### Membrane localization

Use the following jobs in order. Replace the example IDs with successful runs. The first reference job uses the C++ serial executable generated by reference.pbs. The comparison job emits raw diffs for inspection. Only the duplicated terminal frame and records may be removed. The validation job runs the compact assertions, including the original populations.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/localization.pbs
python3 -B rust/pbs/extract_localization.py target/pbs/311633.bcm11
qsub -v SOURCE_JOB=311633.bcm11 rust/pbs/compare_localization.pbs
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311633.bcm11 rust/pbs/local_capture.pbs
qsub rust/pbs/validation.pbs
```

The three explicit models use 100 particles of each soluble type and 3,755 surface sites. Compare reduced and original populations for all three. Add contacts and repeated release separately for soluble pairs and attachment in the fast case. Require exact agreement with the reference on copy numbers, trajectory digests, event tables and the random cursor. Restore v9 after every step. Validate each of the four soluble site balances and the surface balance. Verify mixed macroscopic rates, a planar encounter with both groups anchored, an invalid mobility before table initialization and propagation of the resulting four-member component. On PBS compare 2,048 mixed contacts with the theoretical probability at separation 1.002 nm within six binomial standard errors. These probes exercise short paths through the solver. They do not establish equilibrium or production-scale performance.

For the two implicit models, use the same serial build and the dense contact job above. Regenerate all localization fixtures together. Keep the 18-row disk reference from the GSL quadrature job separate.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/disk_capture.pbs
qsub -v SOURCE_JOB=311633.bcm11 rust/pbs/compare_reservoir.pbs
python3 -B rust/pbs/extract_localization.py target/pbs/311633.bcm11 target/pbs/311635.bcm11
cmp target/pbs/311638.bcm11/disk.txt rust/tests/fixtures/localization/disk.tsv
qsub rust/pbs/validation.pbs
```

Compare two original populations with 100 and 665 rods per type, both with 3,755 implicit sites. The additional 11,900-site probes force persistent and repeated captures. Test all 110 frames for the same table and cursor invariants as above. Restore v10 at each step, validate the graph independently of the reservoir and reject rehashed snapshots with impossible occupancy, pose or particle type. Test both orders of dimer formation and surface attachment, retaining each height during lateral movement. The combined-order tests use geometric invariants. They lack independent C++ traces. The PBS ensemble uses 2,048 seeds at a site gap of 1.5 nm with a six-binomial-standard-error bound.

Check release probabilities to 1e-14 absolute error. For the capture area, use 0.0002 nm² absolute tolerance at rates below 2 and 0.005 nm² at 20. The reference searches for a blocking distance by bisection. Rust computes its resulting flux from the release probability and caps it at the integrated disk flux. At zero off rate only the integrated flux is used. These checks cover two diffusivities and three off rates at the specified density.

### Propagation and secondary inventory

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/propagation.pbs
python3 -B rust/pbs/extract_propagation.py target/pbs/311644.bcm11
cargo test --offline --locked -j1 --test coupled propagation:: -- --test-threads=1
cargo run --locked --offline -j1 --example inventory >target/other.tsv
diff -u rust/tests/fixtures/inventory/other.tsv target/other.tsv
```

Use a successful reference job ID. Check free, near, dense capture, repeated release and ten-particle traces on the plane and sphere. All 110 frames have raw digests. A second digest on a row denotes canonicalized signed zeros printed at six decimal places. The extractor verifies the original frame first. The test accepts only the exact original or the same frame after replacing negative zero with positive zero on both sides. In the original run, one curved-capture frame and four curved-cycle frames required this rule. Counts, cursor positions, event records and association tables have no tolerance. Run both unmodified propagation inputs to step ten with a split at five.

The inventory example loads each secondary input without instantiating a simulation. Review each difference before replacing the fixture. It covers sample_inputs outside VALIDATE_SUITE and all of run_code_tests. The add validation rows use parms.inp from the same directory as the base. Of 68 additional inputs, 55 fresh models and five additions validate directly. Two more historical inputs need an explicit count. Four paths lack template files. The inventory records missing files and malformed syntax separately from unsupported solver options. PBS copies the complete .mol and .inp trees as well as the example source.

### Box restart with an added species

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/add.pbs
python3 -B rust/pbs/extract_add.py target/pbs/311650.bcm11
cargo test --locked --offline -j1 --test coupled add:: -- --test-threads=1
```

Replace both example job IDs with successful equivalents. The serial job runs in separate directories before and after the addition. The original engine writes DATA/rng_state but reads rng_state from the working directory. Verify that both the restart and random state were copied unchanged. Use nItr 11 and 21. An earlier six-iteration serial probe failed with SIGFPE. The two smaller models exercise unbound and occupied starting states. Use PBS for the 100+100 population and the three unmodified box pairs.

The add comparison uses serial mode. Verify the ten pre-add steps, the boundary at step ten and ten more steps. The old program omits the post-add trajectory at the boundary, repeats the final frame, and counts nine rows per A+B pair while writing six. Verify those conditions in the extractor. Check counts at the boundary, then all printed coordinates and random cursors for steps eleven to twenty. Test the default path separately with the CLI. Preserve the existing particle record and bound site at the switch. Compare direct and segmented v11 endpoints byte for byte. Reject mode changes, stale input fingerprints, impossible durations and invalid additions.

### Legacy random streams

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/rng.pbs
python3 -B rust/pbs/extract_rng.py target/pbs/311658.bcm11
cargo test --offline --locked -j1 --test gsl -- --test-threads=1
```

The reference job uses the serial executable at seed 123 with 1 and 108 independent points. Use successful job IDs. Verify the input template, word widths, cursor range and iteration pairing before extraction. Normalize trailing whitespace in the textual C++ restart. Keep all 5,000 binary bytes. Compare the freshly seeded state file at 17, then verify states at 34 and 39 both from a fresh run and from the step-17 import. Check the XYZ digests at steps 20, 30 and 39. Resume once more at 22 from a native file. Require identical final native snapshots across all paths. The larger case crosses multiple MT19937 block boundaries. Unit tests exercise both cursor endpoints, invalid words, wrong lengths, padding and degenerate states. CLI tests reject missing or conflicting stream arguments and check for unintended output.

### Serial reader verification

Submit `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/export.pbs` with a successful reference build ID. Require verified messages for 1, 108 and rapid, followed by exit=0. The job runs Rust to step 39, compares the GSL streams at 17, 34 and 39 and runs C++ twice in fresh directories, once from each writer’s numbered checkpoint at step 17. Compare all five output files byte for byte. Compare the trajectory suffix, common count rows and final stream with the uninterrupted serial run. The rapid case increases both rates and requires mixed states. C++ may warn about the absence of an earlier trajectory in the fresh directories. Grid cell IDs can differ at the boundary as the serial writer records pre-move cells. Use the reconstructed trajectory for comparison.

### Independent population edits

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/independent.pbs
python3 -B rust/pbs/extract_independent.py target/pbs/311750.bcm11
cargo test --locked --offline -j1 --test serial --test complexes -- --test-threads=1
```

Use the actual reference and output job IDs. Use 24 initial particles and one persistent tracer in a 1,000 nm cube. For the three source and sink controls compare 30 frames including the starting states, each live count, all positions and every saved GSL stream digest. The reference can count already retired sites in the XYZ header. Reconstruct that original header for its hash and separately require Rust to write the live row count. The reference stopped before completing a pure decay probe and after seven steps in a longer reuse run. Use the complete seven-step reference for reuse and check pure decay with Rust invariants. Large Poisson means remain outside this comparison.

Restore from every native snapshot. Explicitly test missing, duplicate, out-of-range, redundant and trailing entries in a checksummed v12 order. Require failed placement to preserve the snapshot, keep retired IDs absent and check unrelated links after compaction. The original v1 fixture continues to test legacy loading. Run the ensemble checks using validation.pbs.

### Independent particles in a sphere

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/free_sphere.pbs
python3 -B rust/pbs/extract_free_sphere.py target/pbs/311739.bcm11
qsub -v SPHERE_JOB=311739.bcm11 rust/pbs/free_sphere_export.pbs
cargo test --offline --locked -j1 --test coupled --test complexes sphere -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Replace IDs with completed equivalent jobs. The unmodified reference stopped after frame zero for an independent sphere. The first job saves guard.diff, recompiles a private copy of the serial entry point against the original objects and skips the implicit lookup when no implicit surface exists. The tracked C++ sources remain unchanged. The short creation and removal cases set transitionWrite to 1 in the serial copy to avoid a zero default for nItr below 10. Serial RNG output is enabled for cursor comparisons.

Compare 11 frames each for free motion, near-wall reflection, state changes and creation with a zero removal rate. For a nonempty removal pool the GSL binomial call consumes a draw even for probability zero or one. Compare seven frames including the initial frame for active removal. The longer serial run stopped after step 6. At steps 5 and 6 C++ overstates the XYZ row count by two. Verify both raw hashes by reconstructing the serial header, then compare the corrected frame hashes and every CSV row and cursor. Test native restore from every frame. The state-change case also compares a real serial step-5 restart and GSL stream through step 10. The export job tests the converse with the guarded serial reader on all three fixed-population cases.

Check the exact radius, points just beyond it, same-size cube and sphere imports, a checksummed native record outside the wall and repeated slot replacement. Rigid groups must preserve all internal distances within 0.000004 nm in printed XYZ and stay inside the radius to 0.000001 nm. These are geometry tests for fixed groups, without a serial trajectory claim.

The release suite uses 256 seeds with R = 100 nm. The initial uniform tracer has expected squared fractional radius 3/5 and variance 3/7 − 9/25. With mean births λ = 0.6022 × 4π/3 per step and survival s = exp(−0.1), the number of surviving births after 200 steps is Poisson with mean λ(1−s²⁰⁰)/(1−s). Both sample means must fall within six standard errors.

### Soluble point pairs in a sphere

```bash
qsub -v SPHERE_JOB=311739.bcm11,SOURCE_JOB=311340.bcm11 rust/pbs/sphere_pair.pbs
python3 -B rust/pbs/extract_sphere_pair.py target/pbs/311745.bcm11
cargo test --offline --locked -j1 --test coupled --test turnover spher -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Supply the no-surface reference and the original object build. The job reuses the guarded main and adds the same guard to a private copy of the spherical collision sweep. The first guard alone was insufficient for the interacting case. Compare 11 frames, cursors, counts, event and association tables per case for random placement, surviving contact, stable binding, repeated release, near-wall translation and three competing pairs. Restore native v4 from each step. Test packed relocation, a released endpoint on the wall, an invalid dimer translated into the bounding cube, birth near the wall and rollback when the child radius exceeds the diameter.

The three-pair case spans four z layers of width 12.5 nm. A 15 nm z separation can span two layers while remaining within the 16.697 nm radial cutoff. The first-step cursors are 52 for full search and 50 for serial comparison. Only this probe uses `--serial-neighbors` for the reference. Check native replay in both modes and require cross-mode restore to fail. Use stable IDs after removal when mapping a candidate to its cell.

The statistical control places two points at contact along a chord at y = 24.975 nm in a 25 nm sphere. Across 8,192 seeds compare the fraction binding on step one with the bulk contact probability 0.36819736011401283 and the fraction releasing on step two with 0.5, each within six standard errors. This tests the chosen bulk kernel near a wall. It does not validate a separate confined-domain Green function.

### Two-site rods in a sphere

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sphere_rod.pbs
python3 -B rust/pbs/extract_sphere_rod.py target/pbs/311667.bcm11
cargo test --offline --locked -j1 --lib --test coupled sphere -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Use completed job IDs for the serial executable and its two-radius traces. At each radius compare a freely initialized rod, a near-wall start, 100 rods, rapid attachment and repeated release. Verify the two ends, center, event tables, counts and random cursor. Check every printed step against the reference and restore from each native snapshot. The two 100-rod regressions and the unmodified inputs run on PBS.

All short two-site controls now require the original coordinate hashes. No numeric tolerance applies to these checks. The earlier XYZ files are retained for diagnosis. Check that v22 records survive every split, including iteration zero. With a recomputed checksum, reject missing, reversed, nonfinite, misplaced and coincident carrier coordinates. Check that a v8 payload remains readable and keeps v8 on subsequent writes.

### Long spherical trajectories and alignment

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/long_sphere.pbs
python3 -B rust/pbs/extract_long_sphere.py target/pbs/311728.bcm11
qsub -v SOURCE_JOB=311340.bcm11,ROD_JOB=311667.bcm11 rust/pbs/sphere_angles.pbs
qsub rust/pbs/validation.pbs
```

Substitute the completed serial build, long run and two-site rod reference job IDs. The long run compares the C++ executable with a frozen Rust build over 1,000 steps for seeds 123 and 1 through 7. Every printed center and site must remain inside the sphere to 0.000002 nm. The same tolerance applies to lengths in the six-decimal XYZ output. Verify every occupancy flag, cumulative association count and the final 5,000 RNG bytes. Resume the native run at step 333 and compare final coordinates, RNG and snapshot byte for byte. The extractor uses only the serial outputs after checking the inputs. The release regression repeats the interrupted runs and compares FNV-1a hashes of 1,001 occupancy bytes and the final RNG file.

| Radius in nm | Mode | Events per trajectory | Maximum component difference in nm | Regression ceiling in nm |
| --- | --- | --- | --- | --- |
| 70 | capture | 1 | 0.000001 | 0.00000101 |
| 341 | capture | 1 | 0.000001 | 0.00000101 |
| 70 | cycle | 225–387 | 0.000238 | 0.000250 |
| 341 | cycle | 43–316 | 0.052505 | 0.053000 |

The table records job 311728. After matching the serial wall correction arithmetic, job 311742 measured cycle maxima of 0.000172 and 0.052410 nm. All 32 histories and terminal streams matched in both runs. The ceilings track those specific seeds and printed coordinates. They do not establish an error bound for other simulations.

The angle diagnostic instruments a job-local copy of a single C++ translation unit and checks the two trajectories against the uninstrumented executable. At radius 341 nm, seed 123, step 3, the normal residual for a 0.0001 nm leg increased from 4.97e-9 to 9.95e-9 nm during alignment. Both results pass the original 1e-8 nm component tolerance. Through stage 7bg Rust normalized the leg first and turned toward the inward direction. The next change reproduces the reference's component-wise sign choice for two-site rods. Unit tests cover both signs above and below the threshold, zero tilt and the separate normalized rotation still used by wider bodies.

For the current regression run the long job twice, once as above and once with `qsub -v SOURCE_JOB=311340.bcm11,SPHERE_HOLDOUT=1 rust/pbs/long_sphere.pbs`. The latter uses seeds 8 through 15. Run `python3 -B rust/pbs/extract_long_sphere.py target/pbs/312230.bcm11 --holdout` to regenerate `holdout.txt` from C++ only. Use the new job ID. Both sets are exercised by the release job. The table below gives component differences in nm. The ceilings apply only to the stated seed sets.

| Radius | Mode | Original seeds, job 312317 | Seeds 8–15, job 312318 |
| --- | --- | ---: | ---: |
| 70 | capture or cycle | 0 | 0 |
| 341 | cycle | 0 | 0 |
| 341 | capture | 0 | 0 |

All 64 histories, event totals, full terminal RNG files and native continuations matched. Compare nine position components per frame at the six printed decimals. Require all nine printed values to match. Job 312308 still differed by one printed unit on the binding site's y coordinate at frame 221 for sustained attachment with seed 13 at radius 341 nm. Using the serial tangent-plane displacement and mass-weighted center for bound motion eliminated that difference in jobs 312313 and 312314. The earlier jobs 312231 and 312230 measured up to 0.010433 and 0.019709 nm on repeated large-sphere release.

The first rotation trace in 312290 exposed an error of about 4e-9 nm after the second bend. It grew by several orders of magnitude by the third attachment. The diagnostic runs used private copies of the association code. The normal comparison, world-coordinate rotations, first-step motion of the implicit carrier, subsequent reuse of its measured length and the order of reflection corrections all matter. The long comparison uses the unmodified serial binary. Its duplicate terminal frame is checked before removal. Use the generated summary and compare the raw XYZ files if a difference recurs.

### Spherical restart extensions

```bash
qsub -v SOURCE_JOB=311340.bcm11,ROD_JOB=311667.bcm11 rust/pbs/sphere_add.pbs
python3 -B rust/pbs/extract_sphere_add.py target/pbs/311683.bcm11 target/pbs/311667.bcm11
cargo test --locked --offline -j1 --lib --test coupled sphere -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Replace the sample IDs with matching successful jobs. Extract the pre-add cases first. Check that the C++ reader used the exact restart and state bytes from step 10. As for the box, the trajectory omits the initial frame, duplicates the last one and counts nine rows per rod pair instead of six. Check the header discrepancy before normalization. Compare all common frames, the random stream cursors, counts, event and pair tables. Check v11 replay under both placement policies and reject switching modes. The native geometry test forces soluble binding before, between and after the two surface captures. It checks bond and site constraints during diffusion and after release. Use PBS for both 100+100 rod cases.

To investigate particle order, use `qsub -v ROD_JOB=311667.bcm11,ADD_JOB=311683.bcm11 rust/pbs/compare_sphere_add.pbs`. The job preserves raw XYZ differences for both the full neighbor set and the restricted neighborhood. Inspect the diffs and the count output in job.log. Its exit code only covers running the diagnostic. The release tests enforce the comparisons. At step 12 of the 70 nm run the second species' rod with zero-based index 77 sees both a surface and a possible soluble contact. Early versions drew its pair variate first. In the serial cell traversal, each particle checks its surface after the pairs arriving from earlier cells and before outgoing pairs. Preserve this order even for an endpoint whose soluble partner has already had its own reaction draw.

### Equal mobility and default loop cooperation

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/equal_localization.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/coats.pbs
python3 -B rust/pbs/extract_defaults.py target/pbs/311690.bcm11 target/pbs/311701.bcm11
cargo test --locked --offline -j1 --test assembly --test coupled -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Use the corresponding completed job IDs. The explicit localization case has D = 5 for the soluble rods and both mobile surface axes. Compare free motion, soluble binding, attachment and rapid release at seed 123. The persistent attachment case differs by one printed unit in y for the two M rows at steps 2 and 5 and the three A rows at step 7. The original step-1 restart shows a difference below 0.0000001 nm between the two computed poses. Recheck the serial frame hash before allowing 0.000001 nm on those coordinates. All other fields and frames require exact matches.

ParsedRxn inherits the unit loop cooperation factor from ForwardRxn. Test omitted versus explicit unity and reject negative values. Compare three six-reaction inputs with distinct or identical site pairs, repeated release, conserved inactive sites, a shared observable label and both product orderings. Run all population cases under PBS.

### Rigid-site rate conversion

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/branch_rates.pbs
python3 -B rust/pbs/extract_branch_rates.py target/pbs/311717.bcm11
cargo test --locked --offline -j1 --lib --test coupled -- --test-threads=1
```

Use successful reference job IDs. Compare six site rules at equal macroscopic rates of 50 and 1,000,000 in the input conventions, leaving the center exclusion at zero. Read both converted forward and reverse rates from the C++ restart for the symmetric and distinct pairs. The two short traces at these rates remain unbound. At 98 for symmetric pairs and 196 for distinct pairs, require both formation and release in the observable table. Check all four trajectories, shared labels, event tables, stream cursors and intermediate native restarts. Separately check that changing length3Dto2D leaves bulk motion unchanged and scales the planar pair kernel and finite-reservoir capture and release calculations. Reject zero, negative and nonfinite lengths, contradictory rate labels and rates above the diffusion limit.

### Parameter-only restarts

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/schedule.pbs
python3 -B rust/pbs/extract_schedule.py target/pbs/311719.bcm11
cargo test --offline --locked -j1 --test schedule --test gsl -- --test-threads=1
```

Use matching completed job IDs. The serial job compares a scheduled restart at step 39 against an uninterrupted run to 59 for 1 and 108 points. Require identical final streams and scheduled states at steps 44 and 55. Compare common count rows and trajectory bytes at 42, 49, 56 and 59. Rust also writes an initial XYZ at 39. The native runs must have identical snapshots after the extension and after direct execution. The pair test extends twice with different sampling schedules. Check that the original model fingerprint is still required, a changed time step is rejected and no files are created on invalid input.

### Numbered C++ export

The GSL tests resume both numbered checkpoint pairs at steps 17 and 34 for each population. They verify that the boundary is skipped on resumption and that the text, GSL and native terminal files match. The no-RNGwrite case checks the default interval at steps 4 and 8, including a zero-step continuation and an ordinary run without export. To exercise the scheduler wrapper, run the numbered import example in README.md with the successful export job ID. Compare restart.rsdat, restart.dat, rng_state and both files at step 34 against the original Rust output. The restarted directory should contain no numbered checkpoint at 17.

### Bonded complex snapshots

The quick suite checks absolute cadence, restart schedule changes, no output on invalid intervals, C++ export metadata, empty arrays, parallel bonds and local indexing across components. The pose test reconstructs points, collinear and nonplanar templates, including an exact half-turn. The full suite uses Python 3.8+ with its standard library to parse 12 snapshots and compare them with unmodified C++ output from job 311759.bcm11. To repeat the comparison locally after a debug build, use the first command below. To regenerate the fixtures, run the following two commands with a successful serial build ID and the resulting completed job ID respectively.

```bash
python3 -B rust/tests/check_bonded.py target/debug/groove
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/bonded.pbs
python3 -B rust/tests/check_bonded.py --extract target/pbs/311759.bcm11
```

The three seed-123 cases cover a point pair, two different sites with asymmetric angles, and identical sites with repeated release. Require exactly 3, 6, 9 and 10.json. Compare parsed bond types, edge endpoints and names after indexing by centers within 1e-10 nm. For identical symmetric sites the endpoints may interchange. Accept either quaternion sign within Euclidean distance 1e-10 and require unit length within 1e-12. The serial comparison covers two-member groups. The fixed three-member component is a Rust-only test.

### Conditional three-site assembly

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/cooperative.pbs
python3 -B rust/pbs/extract_cooperative.py target/pbs/311767.bcm11
cargo test --offline --locked -j1 --lib site_rules -- --test-threads=1
cargo test --offline --locked -j1 --test coupled --test assembly cooperative -- --test-threads=1
```

Use successful build and trace job IDs. With the original nItr of 2, C++ sets both checkPoint and transitionWrite to zero by integer division and stops during the first step. The job explicitly sets both to one for that run. The extractor compares the nonduplicated frames, copy numbers and observable against the first two records of a longer 100-particle run. Four two-body cases also exercise free motion, equal sites, distinct sites and repeated release. Verify all 55 frames, RNG cursors, v7 restarts, pair counts, events and the shared leg observable. The 100-particle Rust test is reserved for PBS.

The original 45 declarations have the same rates, so matching their trajectories cannot establish correct conditional rate selection. The unit test assigns distinct values to each occupation class and checks all 16 auxiliary masks in both orders for each of six products. It also covers bit 63 on a synthetic template. Negative tests cover duplicate site conditions, inconsistent off rates, conflicting overlaps and missing or partial geometry. The secondary inventory now validates 23 fresh inputs and five additions out of 68 files.

### Soluble rigid assemblies in a sphere

```bash
qsub -v SPHERE_JOB=311745.bcm11 rust/pbs/sphere_assembly.pbs
python3 -B rust/pbs/extract_sphere_assembly.py target/pbs/311770.bcm11
cargo test --locked --offline -j1 --test coupled --test assembly assembly -- --test-threads=1
```

Supply the successful sphere_pair build ID and the resulting reference job ID. This binary bypasses two lookups for an absent implicit surface. The extractor checks the templates and all 110 XYZ frames from the ten two-body runs, including the radial extent of every center and site. It checks a duplicate terminal record before dropping it. Compare frame digests, counts, GSL cursors, pair and event tables, shared labels where present and a v5 or v7 restore at every frame.

Compare the bound controls with their translations by 96 and 83 nm along z. Before reflection the translated paths agree within 2e-6 nm. Without reflection the first crossings are at steps 3 and 2 respectively. In the seven-site case the unreflected centers stay below 98 nm while a site exceeds 103 nm. The separate x shifts are near-wall contacts and can change the chosen binding orientation. Negative tests include a point inside the bounding cube but outside the sphere, an invalid checkpoint, spans larger than the diameter and a rejected join that succeeds in the corresponding cube. On PBS run both reflected dimers through 2,048 steps, check the graph on every step, restore every 128 steps, and compare each state after a split at 733.

### Bond event log

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/bond_events.pbs
python3 -B rust/pbs/extract_bond_events.py target/pbs/311772.bcm11
cargo test --locked --offline -j1 --test bond_events -- --test-threads=1
```

Use successful job IDs. Compare all 80 serial event rows in ten examples, including simultaneous changes, a reversed pair, a coupled release and an empty log. For implicit/cycle, the C++ box writer only logs BOND in the branch where reactMol1 is the carrier. With the carrier second, the C++ log contains four BREAK rows. Check these directly and recover the four missing captures at 1, 3, 5 and 9 from the single-particle copy counts. The other nine files compare byte for byte. The separate shared-surface escape test checks the carrier and rod site numbers.

Split every case at step three and compare concatenated logs and final snapshots. Also check a zero-length segment, a sparse timeWrite, disabled and invalid options, the original accocDissocWrite spelling in restart.dat, canceled point releases, loop closure and a rejected loop break. A step's temporary events are excluded from checkpoint data.

### C++ monomer list import

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/independent.pbs
python3 -B rust/pbs/extract_independent.py target/pbs/311750.bcm11
cargo test --locked --offline -j1 --test serial serial_removal -- --test-threads=1
```

Use completed job IDs and retain the exact serial files including null state labels. The import tests start at step 3 for reuse, step 1 for growth and step 2 for zero intensity. Verify the live XYZ records, counts and following GSL stream hashes at every remaining step. Use the original serial XYZ header in the frame hash. Restore a second time through a native snapshot after each step. Compare the final coordinates and RNG bytes against continuous Rust execution. A storage-order import previously gave the same final RNG in reuse but a different coordinate at line 25 of final_coords.xyz.

Reject wrong lengths, missing or duplicate members, assignments to another type, out-of-range slots and invalid integers. A nonremovable template can have an empty list. C++ supplies no original stable IDs after reuse.

### Source and sink export

```bash
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311750.bcm11 rust/pbs/population_export.pbs
cargo test --offline --locked -j1 --test gsl -- --test-threads=1
```

Use successful reference and independent trace job IDs. This job tests zero, reuse and growth with splits at 2, 3 and 1 respectively. Set CONTROL_ONLY=1 to check the serial writer and reader alone. The full job requires identical live XYZ records, counts, event tables and random streams when the original serial reader loads either writer's checkpoint. Compare iteration labels and every coordinate after omitting only numeric XYZ length headers. The C++ writer can report retired rows. Rust writes the current population and two rows per point.

The unmodified C++ reader at 8159fc9 restores the box width and leaves xLeft and xRight at zero. Creation uses these bounds. On both restart files the original reader produces x = 0 for all new particles. Job 311788.bcm11 exposed this at the first post-restart birth in reuse. A separate compute-node reader reinstates only the two bounds, with the exact diff in reader.diff. Job 311790.bcm11 verified this reader's live rows, counts and stream against uninterrupted execution. No repository C++ file is changed. Native tests compare the template and reaction sections token by token, preserve saturated rates and source radii, and reimport the generated checkpoints before comparing the final output.

### Reversible point-pair import

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/point_reference.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_pair_restarts.py target/pbs/311559.bcm11 "$work/samples"
diff -qr rust/tests/fixtures/serial_pairs "$work/samples"
cargo test --locked --offline -j1 --test coupled serial_pair -- --test-threads=1
```

Substitute the successful serial build and point reference job IDs. The extractor checks the original trace, iteration and stream length before copying eight pairs. The history example contains two distinct nonunit weights. The dual example covers a reaction written in reverse type order. Partial at step 5 has bond anchors 1 then 0. Exercise a self pair, a spectator, competing rules and reversed declaration order too.

At every step from import through 10 compare the serial XYZ digest, copy row and RNG cursor, the continuous Rust link set, cumulative association count, all 624 MT words and cursor, then restore the native snapshot again. Check the seeded path independently. Corrupt partners, list lengths, rate, reaction identity, group membership, bond lists, histograms, counts, weight and survival. Ensure each rejection is for the intended field.

### Reversible point-pair export

```bash
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311559.bcm11 rust/pbs/pair_export.pbs
cargo test --offline --locked -j1 --test coupled serial_pair -- --test-threads=1
cargo test --offline --locked -j1 --test binding serial_single_rule -- --test-threads=1
```

Use successful reference and point reference jobs. Add CONTROL_ONLY=1 to the variable list for the original writer alone. Serial XYZ resumes at the next iteration. Copy numbers include the restart iteration. Compare each stream against the appropriate uninterrupted suffix. The same original reader must then produce byte-identical XYZ, copy counts, event and bond tables and final GSL state for both writers.

Rust tests reimport all 70 numbered files and all seven final files for the network examples. Compare native payloads on import and after continuation, allowing only a permutation of bond rows. A wrong permutation within one product changes future sampling and is covered by partial-5. Test a single rule at iteration zero and after binding, a nondefault same-complex radius, rejection of v3 counter origins and rejection of coupled and planar models before output.

### Spherical point-pair exchange

```bash
qsub -v SPHERE_JOB=311745.bcm11 rust/pbs/pair_export.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_pair_restarts.py --sphere target/pbs/311745.bcm11 "$work/samples"
diff -qr rust/tests/fixtures/serial_sphere_pairs "$work/samples"
cargo test -j1 --locked --offline --test coupled serial_sphere_pair -- --test-threads=1
```

Use a completed sphere_pair.pbs job with the two private guards described in the sphere pair reference section. The six reference restarts come from iteration 3. Check every resumed frame, cursor and count, and round-trip all 60 numbered Rust exports. Replace a center and its site together by (20,20,0) to check radial bounds at radius 25. Test a different radius and an equal-sized box separately.

The exchange script also imports the serial checkpoint through the CLI and compares the resulting XYZ, copy counts, bond tables, event counters and final GSL stream to continuous Rust output. Only the many case needs the serial neighbor mode. The same reverse check runs for the eight box controls with the stock C++ reader.

### Serial numeric arrays

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/array_reference.pbs
cargo test -j1 --locked --offline --test serial serial_array -- --test-threads=1
cargo test -j1 --locked --offline --lib constants_are_local_to_arrays
```

Use a successful stock serial build. The PBS job runs five pairs of short inputs, changing square brackets to parentheses and M_PI to mixed-case pi. Compare both complete XYZ files, copy tables and all 50 pairs of numbered GSL states. Independently, Rust compares the payload after initialization and five steps, ignoring only the input-dependent checksum and fingerprint. Reject invalid field counts, mismatched delimiters, nonnumeric suffixes, NaN outside angle entries, negative diffusion and unsupported point orientations.

### Rigid center overlap

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/overlap_reference.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_overlap.py target/pbs/311818.bcm11 "$work/overlap"
diff -qr rust/tests/fixtures/overlap "$work/overlap"
cargo test --locked --offline -j1 --test coupled serial_rigid_overlap -- --test-threads=1
```

The ten short controls yield six distinct traces. Compare digests, cursors, counts, pair tables, event histograms and native restarts at each iteration. A 10 nm center limit makes the first partner check fail when both templates opt in. Disabling either template changes the outcome, while disabling the distant third template leaves it unchanged. Moving that third center to the projected position of the first tests system rejection independently. Keep the standard 2.3 nm limit for the latter test.

In the two-particle rejected case the first step has two cancellations and cursor 18. There are two prior weights, including the site not reached after selection. Dropping that second site changes the second step. The previous implementation moved the bodies immediately, giving one cancellation and cursor 46. The additional sphere test checks two rejected wall projections in Rust. The serial comparison here covers box center checks.

### Mixed rigid bodies

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/mixed_body.pbs
qsub -v TRACE_JOB=311821.bcm11 rust/pbs/compare_mixed_body.pbs
work=$(mktemp -d)
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311821.bcm11,BUILD_JOB=311827.bcm11 rust/pbs/mixed_repeats.pbs
python3 -B rust/pbs/extract_mixed_body.py target/pbs/311821.bcm11 "$work/mixed" target/pbs/311828.bcm11
diff -qr rust/tests/fixtures/mixed_body "$work/mixed"
cargo test --offline --locked -j1 --test coupled mixed_body -- --test-threads=1
```

Use completed job IDs. The C++ probe verifies the supplied distant COM before deriving a close placement from two rotated sites. It checks that the serial bulk sweep is unchanged by clusterOverlapCheck. In the two-body cycle a successful join on each odd iteration alternates with release on even iterations. An unnecessary full turn split by rotational mobility previously changed the third frame without changing the RNG. Check all site coordinates including spectators.

Compare six cases under PBS, including 472 two-site and 192 seven-site particles in the population control. Each population frame contains 2,952 coordinate rows. Compare both writers' frames, copies, bonds, event and observable tables, plus every numbered GSL stream. The Rust fixture test restores each frame, checks site counts, and exercises the unmodified population model with a split at iteration four. It also reverses template declaration order and verifies that corrupted offsets on either body fail after recomputing the checksum. The reference population uses --serial-neighbors. The additional native population split uses the complete search.

Use the completed compare job as BUILD_JOB. The repeat job uses its binary with the original C++ executable on 12 seeds and three placements per seed. It checks 396 frames including iteration zero and 360 numbered random streams. The large population did not form a bond during its short run. Only the small controls exercise the repeated join geometry here.

For seed 11 at step 8 the seven-site free list in the serial restart is `0 1 2 6 5 3 4`. At step 9 the serial code chooses td3. Stable removal gives td1 despite identical random streams. The regression reuses cycle.inp with the seed-specific placement and checks all frames through the next release.

### Bound-site volume exclusion

Run from the root and substitute successful reference IDs. The reference script reads the two-site contact and cycle fixtures and adds the switch explicitly. The third-particle case also adds one position and increments the population.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/bound_volume.pbs
qsub -v TRACE_JOB=311830.bcm11,SUITE=bound rust/pbs/compare_mixed_body.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_bound_volume.py target/pbs/311830.bcm11 "$work/bound"
diff -qr rust/tests/fixtures/bound_volume "$work/bound"
cargo test --locked --offline -j1 bound_volume -- --test-threads=1
```

All six controls have ten steps. At step two the dimer has GSL cursor 31 with the flag disabled and 39 with the flag enabled. The two occupied ends each add a zero-probability candidate to both particles, and each visit draws twice. The release control loses its bond before the next search, so both traces agree. The third particle adds occupied to free visits. The fixture checks positions, counts, cursors, pair and event tables and native continuation at every frame. The unit test moves a third site directly onto a bound site and verifies frozen conflicts, mobile retries and checkpoint validation with both settings.

The shared comparison in `compare_short.py` checks complete output files including an empty observables file when labels are absent. It verifies that the final serial sample occurs twice before removing one copy. The inventory checks parsing of larger models only. Longer multi-component trajectories and simultaneous retries still need separate comparisons.

Use the guarded sphere build described in the sphere pair section for the following additional controls. The serial executable contains two guards for the absence of an implicit surface. Use the unmodified executable for the box.

```bash
python3 -B rust/pbs/test_compare_short.py
qsub -v SPHERE_JOB=311745.bcm11 rust/pbs/bound_volume.pbs
qsub -v TRACE_JOB=311838.bcm11,SUITE=bound rust/pbs/compare_mixed_body.pbs
qsub -v SPHERE_JOB=311745.bcm11,SPHERE_Z=96 rust/pbs/bound_volume.pbs
qsub -v TRACE_JOB=311840.bcm11,SUITE=bound rust/pbs/compare_mixed_body.pbs
```

At the center of the 100 nm sphere the six serial trajectories agree with the box. Shifting the starting positions by 96 nm along z yields the first wall correction at step 2 for contact-true and step 3 for third-true. Each comparison checks every frame, table and numbered stream. The Python failure probes check truncated output, extra rows, altered duplicate samples and multiple stream differences.

### Grouped counts and point pairs with two states of the same type

Use the original serial build for both reference jobs. Run the comparisons after the respective reference jobs finish, then use the state comparison build in the repeat job. Replace each example ID with the corresponding completed job.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/count_groups.pbs
qsub -v TRACE_JOB=311843.bcm11,SUITE=groups rust/pbs/compare_mixed_body.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/state_pair.pbs
qsub -v TRACE_JOB=311847.bcm11,SUITE=state rust/pbs/compare_mixed_body.pbs
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311847.bcm11,BUILD_JOB=311851.bcm11 rust/pbs/state_repeats.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_count_groups.py target/pbs/311843.bcm11 "$work/groups"
python3 -B rust/pbs/extract_state_pair.py target/pbs/311847.bcm11 "$work/states"
diff -qr rust/tests/fixtures/count_groups "$work/groups"
diff -qr rust/tests/fixtures/state_pair "$work/states"
cargo test --offline --locked -j1 initial_count_group -- --test-threads=1
cargo test --offline --locked -j1 --test coupled state_pair -- --test-threads=1
```

- Adjacent groups, comma separation, lowercase state letters and a split count produce identical output and GSL states for nine points. A trailing bare count after a state group crashed the original executable during initialization in job 311842. Keep that syntax in Rust-only tests. Use explicit states for comparisons.
- Two-point controls cover both endpoint orders, repeated release without a state change, partial association, immediate free conversion and delayed free conversion. The delayed change occurs on step four at seed 123. Reload the native snapshot before every step and compare the bond count, state totals, event files, coordinates and RNG cursor. Reject an identical-pattern target and duplicate independent changes. The additional 117-point comparison uses the original counts and rates with shorter output intervals. No bonds formed there in ten steps.
- Probe 64 seeds each for partial association and independent changes. Compare every numbered random stream and all five output files. For seed 37 in the partial case the separation after step four is 46.769079 nm, within the 47.475800 nm search radius. The z cells differ by two with four cells across 144.22 nm. At step five the serial search skips the visit and reaches cursor 111. The complete search keeps the visit and reaches 117. The repeat job checks this difference explicitly, preserves both directories under grid-comparison, and still requires serial-neighbor agreement for every seed.

### Surface rule and site order

Use a completed serial reference build. Submit the comparison after the trace job finishes. The latter always uses the original C++ executable from that build.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/surface_order.pbs
qsub -v TRACE_JOB=312003.bcm11,SUITE=anchors rust/pbs/compare_mixed_body.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_surface_order.py target/pbs/312003.bcm11 "$work/order"
diff -qr rust/tests/fixtures/surface_order "$work/order"
cargo test --locked --offline -j1 --test coupled surface_order -- --test-threads=1
```

The serial controls put the B attachment before the soluble pair and the A attachment last. In four versions the templates with a reversed site list are neither, A, B or both. Compare persistent attachment, repeated release and repeated soluble pair formation for each version. The extractor checks conservation after permuting the columns back, identical pair and event tables, and identical numbered RNG files. The Rust tests compare each frame with its own serial digest, restore v10 after every step, and check the endpoint numbers in the event log. Missing, duplicate and shared anchor roles must fail at load time. The v11 additions retain the old product as the first output column. Existing snapshots remain tied to the exact input files.

### Planar capture of a body with spectator sites

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/surface_body.pbs
qsub -v SOURCE_JOB=311340.bcm11,BODY_MODE=rotating rust/pbs/surface_body.pbs
qsub -v TRACE_JOB=312009.bcm11,SUITE=surface_body rust/pbs/compare_mixed_body.pbs
qsub -v TRACE_JOB=312011.bcm11,SUITE=surface_body rust/pbs/compare_mixed_body.pbs
work=$(mktemp -d)
python3 -B rust/pbs/extract_surface_body.py target/pbs/312009.bcm11 target/pbs/312011.bcm11 "$work/body"
diff -qr rust/tests/fixtures/surface_body "$work/body"
cargo test --offline --locked -j1 --test coupled surface_body -- --test-threads=1
```

Use successful reference IDs for the two comparisons and the extractor. The shape has one downward site and three other sites. Compare anchor indices 0 and 2, with and without rotational diffusion. Cases cover free motion, persistent attachment, alternating release and a negative x wall. The extractor requires the wall case to diverge from the translated center trajectory at step two. In each case compare all site positions and counts, event tables and ten numbered RNG files. Restore v8 at each step. With a valid new checksum neither a mirror image of all offsets nor a stretched spectator may restore. The mirror test preserves every distance while changing the handedness.

### One rigid type with independent pair and surface sites

Run the eleven references on a compute node. Wait for each job to finish successfully before using its ID. The initial reference build is described above.

```bash
qsub -v SOURCE_JOB=311340.bcm11,PLANAR=1 rust/pbs/surface_pair.pbs
trace=312048.bcm11
tail target/pbs/"$trace"/job.log
work=$(mktemp -d)
python3 -B rust/pbs/extract_surface_pair.py target/pbs/"$trace" "$work/fixtures"
diff -ru rust/tests/fixtures/surface_pair "$work/fixtures"
qsub -v TRACE_JOB="$trace",SUITE=surface_pair rust/pbs/compare_mixed_body.pbs
cargo test --locked --offline -j1 --test coupled surface_pair -- --test-threads=1
cargo test --locked --offline -j1 --lib rotating_dimer -- --test-threads=1
```

The generator checks both copies of the unmodified input and templates. The additional Rust case moves the second center from x = −4.989 to −7.009 nm, checks two anchors on step one, then requires a persistent explicit link and exact native replay from step two. The population case uses all 13 bodies and serial neighbor ordering. The other cases use two supplied centers. For each step require free carriers plus anchors to equal 10,000, free downward sites plus anchors to equal the population, and free lateral sites plus twice the pair count to equal the population. Both spectator counts stay constant. The multi-label table starts at the first positive time. The shared-label test reverses product order and checks the initial sample, a restart at step five and the suffix.

The crowded case exercises four rejected attachments before the first capture at step six. At step three the body centers clear the separation threshold but a spectator approaches another site within 1 nm. Keep both original poses on rejection. Independent Rust tests cover all six orders of creating a pair and two anchors, subsequent rigid motion and rejection of a rotated endpoint with the original bond length and a recomputed checksum.

In the two-body control named `two`, only the x coordinate of the first outer spectator and the y coordinate of the second outer spectator at step ten can differ by one final printed unit (0.000001 nm). The original serial frame is kept in `two-last.xyz` and checked against its raw digest. Both centers agree at full precision. In that run the full-precision site differences were below 5e-9 nm. All other coordinates in this control, all counts, tables and GSL streams require exact matches. The general comparison runs with no rounding exception unless explicitly enabled for this suite.

The PBS-only rotational test uses 4,096 independent one-step proposals per occupancy for the same dimer with one or two carriers. For lateral diffusion coefficients 0.48 and 0.25 nm²/µs respectively, the expected squared displacement in the plane is 4 D Δt. The expected squared azimuthal change is 2 Dr Δt, with Dr obtained from the inverse cube of the sum of the reciprocal cube roots of the individual angular diffusion coefficients. Check both means against six standard errors and require an unchanged center height on every proposal.

The full reference includes a direct C++ planar join after two independent captures. For this extra case the intrinsic pair rate is 1,500. The separate native replay test uses 30,000. Only use a completed reference with exit=0 in the comparison job. Omitting PLANAR skips the costly table construction. The resulting ten-case extraction will lack the six planar files.

### Changing reversible point pair rates

Run `cargo test --offline --locked -j1 --test rate_restart -- --test-threads=1` to replay the four reference suffixes. Both distinct and identical partners have an occupied case and an unbound case with surviving encounter history. The tests check trajectory, count, event and bound-pair digests, all nine numbered GSL states per case and the first updated encounter values. They also exercise immediate resave, split continuation, inconsistent identity, invalid edits and a damaged history marker with a recomputed checksum.

Recreate the fixtures with a completed serial reference build as SOURCE_JOB. Substitute the new trace ID below. Run the extraction from the repository root.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/rate_restart.pbs
tmp=$(mktemp -d)
python3 -B rust/pbs/extract_rate_restart.py target/pbs/312049.bcm11 "$tmp"
diff -ru rust/tests/fixtures/rate_restart "$tmp"
qsub -v SOURCE_JOB=311340.bcm11,TRACE_JOB=312049.bcm11 rust/pbs/compare_rate_restart.pbs
qsub -v INPUT=target/pbs/312049.bcm11/pair-history/before/base.inp,ADD=target/pbs/312049.bcm11/pair-history/after/rates.inp,IMPORT_CPP=target/pbs/312049.bcm11/pair-history/after/restart.dat,CPP_RNG=target/pbs/312049.bcm11/pair-history/after/rng_state rust/pbs/run.pbs
```

The comparison resumes C++ from Rust exports at steps 2 and 5. Check for eight verified suffixes and exit=0. The final command tests the PBS import path. Compare its DATA/rng_state to pair-history/after/DATA/rng_state in the trace job. The serial continuation omits the initial frame and duplicates the endpoint. The extractor includes the original step 1 frame and keeps a single final frame.

### Two mobile templates and one shared plane

Use the serial build job for SOURCE_JOB. After the first job succeeds, substitute its ID in both the extraction and comparison.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/surface_network.pbs
trace=312062.bcm11
work=$(mktemp -d)
python3 -B rust/pbs/extract_surface_network.py target/pbs/"$trace" "$work/fixtures"
diff -ru rust/tests/fixtures/surface_network "$work/fixtures"
qsub -v TRACE_JOB="$trace",SUITE=surface_network rust/pbs/compare_mixed_body.pbs
cargo test --offline --locked -j1 --test coupled surface_network -- --test-threads=1
```

The 19 controls cover both 41-body model variants, isolated and near encounters, symmetric and cross-type joins, repeated release, capture with and without an indirect partner, disabled fallback rates and a four-member cycle. In the direct-pair control, widening the loop cutoff cannot create a second bond. The two positive four-member controls each form two dimers, one join and one loop. At the end they must have four links and three association events. The carrier count falls at step six in the mixed capture control. Require a fresh native restore at each iteration, identical counts and event tables, and exact agreement on all 190 numbered random states in the PBS comparison.

The two near-pole controls use the serial threshold of 0.0001 radians for computing omega from normals. Check omega immediately after that turn. The later axial rotation can change its projection. The printed-coordinate comparison permits at most one last-place unit on the y axis of the first center and its first and third sites in carry at step 8, and the last site of the final body at step 10 in closure and chain. In those rows the unrounded differences were below 1e-8 nm. The original frames are hashed and every other field must match. This exception is enabled only in the surface_network comparison.

### Axial surface partner

The following generates and checks 28 ten-step traces. Substitute a completed job ID after the first command.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/axial_surface.pbs
trace=312072.bcm11
work=$(mktemp -d)
python3 -B rust/pbs/extract_axial_surface.py target/pbs/"$trace" "$work/fixtures"
diff -ru rust/tests/fixtures/axial_surface "$work/fixtures"
qsub -v TRACE_JOB="$trace",SUITE=axial_surface rust/pbs/compare_mixed_body.pbs
cargo test --offline --locked -j1 --test coupled axial_surface -- --test-threads=1
```

The first ten cases cover the original population and short controls with isolated contacts, reversible joining and two types using the same carrier pool. The moderate release rate in anchor_cycle produces no release in the observed window. The separate escape case produces a release after each capture. The other 18 cases cover approach along six coordinate directions at time steps of 1, 2 and 4 µs, with 10,000, 6,000 and 4,000 carriers respectively. The positive x controls start at a center height of 20 nm. The other five start at 21 nm. All 18 form a link at the first step. Seven then attach as a pair. The negative x and negative z controls test a common wall reflection during the join.

Check all 280 numbered RNG files, the five output tables and all 308 frames. The only allowed coordinate differences are one last printed unit on the axial center x in carry4 step 7, and the middle site's z in probe1_1 step 6 and probe2_1, probe2_2 and probe2_4 step 1. In these rows the full-precision differences were below 1e-8 nm. Tests verify the raw frames before comparing. Independently flip each axial offset in a checksummed restart. Each edit must fail, including the one that reverses the chosen reference direction.

### Explicit population for historical cooperative models

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/legacy_counts.pbs
trace=312076.bcm11
work=$(mktemp -d)
python3 -B rust/pbs/extract_legacy_counts.py target/pbs/"$trace" "$work/fixtures"
diff -ru rust/tests/fixtures/legacy_counts "$work/fixtures"
qsub -v TRACE_JOB=312076.bcm11,SUITE=legacy_counts rust/pbs/compare_mixed_body.pbs
qsub -v INPUT=sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms_kd100_10x.inp,LEGACY_COPIES=clat=100,UNTIL=10,SEED=123 rust/pbs/run.pbs
cargo test -j1 --locked --offline --test coupled legacy_counts -- --test-threads=1
cargo test -j1 --locked --offline --lib historical_rate_classes -- --test-threads=1
```

Use the completed first job for both trace references. The C++ reader needs modern input. The generator supplies a count and renames the two rate keys in a private copy. The extractor reverses those edits and compares the original short input. The comparison job feeds the uncounted version to Rust. For each variant replay a 100-body population and four two-body controls with the original near-contact rates, forced same-site joining, forced distinct-site joining and repeated release. Check all five tables, 110 frames and 100 numbered GSL files across the two variants. The original rates are too low for the short controls to test every condition. A unit test independently checks all 45 per-variant rates by occupied endpoint count, symmetry and units. Other tests require the exact declared name, reject an omitted or conflicting count, and compare scheduled restart to uninterrupted execution.

### Six-site thin box

Use a completed serial build for SOURCE_JOB. After the first command succeeds, substitute its job ID for TRACE_JOB and the extractor directory.

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/slab.pbs
qsub -v TRACE_JOB=312084.bcm11,SUITE=slab rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_slab.py target/pbs/312084.bcm11 target/slab-controls
diff -ru rust/tests/fixtures/slab target/slab-controls
cargo test -j1 --locked --offline --test coupled slab:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

The 19 two-body controls include four forced joins, four releases, wall motion, a high-rate miss and eight orientations. Seeds 1, 3, 4, 6, 7 and 8 reach the plane. Compare eleven frames, ten RNG files, all counts, events and 500-bin transition output per case. Quick tests reduce only the matrix size to four bins. Release tests also replay the four 200-body controls at 500 bins and restart every frame.

Each full population uses seed 123 with serial neighbor order. Through step nine the trajectories and full RNG records agree. In the last C++ frame the d sites of zero-based bodies 8 and 14 are 0.857508 nm apart, inside a 1 nm exclusion. Rust resamples both moves, leaving 2.390756 nm and advancing the cursor from 253 to 281. The portable test verifies the Rust digest and reconstructs the exact C++ digest by restoring only those fourteen rows. The PBS comparator pins both complete trajectory SHA-256 hashes, checks the other tables byte for byte and requires the exact cursor change with all other RNG bytes identical. The [instrumented serial control](reports/093438f6446d/README.md)
traces the missed pair to nonadjacent center cells. The Rust check
of the proposed positions still enforces the exclusion.

### Six-site serial restarts

Use the [two-body CLI example](README.md#six-site-serial-restarts)
and these checks from the repository root. The four fixtures
exercise `a_bound`, `d_cycle`, `surface3` and `surface4`. The extractor
retains both GSL records and all populated transition cells. The
negative tests change the carrier order, capacity, site, species,
component count, table width and association total.

```bash
cargo test --locked --offline -j1 --test coupled serial_slab -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
bash rust/reports/093438f6446d/verify.sh
```

Use PBS for the 500-bin tables and the C++ diagnostic. Substitute
successful job IDs before starting dependent commands. Use one solver
revision for the matrix, Rayon and hybrid builds. The diagnostic uses
the retained object files from `reference.pbs` and compiles a modified
copy of the serial main only in the job directory.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/slab.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,SLAB_JOB=312084.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,SLAB_JOB=312084.bcm11 rust/pbs/slab_probe.pbs
qsub -q kevlishvili -v SLAB_JOB=312084.bcm11,PROBE_JOB=315379.bcm11,MATRIX_JOB=315380.bcm11 rust/pbs/slab_population.pbs
qsub -q kevlishvili -v REVISION=$(git rev-parse HEAD) rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -l walltime=00:20:00 -W depend=afterok:315383.bcm11:315384.bcm11 -v DIMERS_JOB=315380.bcm11,RAYON_JOB=315383.bcm11,HYBRID_JOB=315384.bcm11 rust/pbs/assembly_types_parallel.pbs
```

The shared `five_type.pbs` driver accepts either `SLAB_JOB` or
`CROSS_JOB`. The slab run uses all 19 two-body cases, the documented
seeds and no rounding exceptions. The original reader omits the empty
observables file when restarting. Require its absence on all three
stock paths. Compare the other four tables, XYZ output and every
subsequent saved random state. `slab_population.pbs` separately checks
the four `kd*` populations against both original and diagnostic output.
Add `--local` to the archive verifier to compare the retained job
summaries and regenerate the compact fixtures.

### Three-type surface adapter

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/adapter.pbs
qsub -v TRACE_JOB=312097.bcm11,SUITE=adapter rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_adapter.py target/pbs/312097.bcm11 target/adapter-controls
diff -ru rust/tests/fixtures/adapter target/adapter-controls
cargo test -j1 --offline --locked --test coupled adapter:: -- --test-threads=1
cargo test -j1 --offline --locked --lib carrier_and_explicit
```

Substitute completed reference and trace jobs. The extractor records zero-based line edits to ap2cla/parms.inp, fixed-width coordinates and the two serial observables in each case file. The trace contains the raw count header, eleven samples, coordinate digests and ten random cursors. Keep four-character type names in columns 18 through 21.

The 37 controls include the original population, six independent joins and six cycles, nine initial orientations, and held, released and inactive contacts for all three targets. Active contacts attach to a carrier at step one and form the explicit link at step two. Inactive controls keep the adapter free. Check all 23 counts and the two observables and resume after every frame. PBS checks complete XYZ, copy, pair, event, observable and RNG records. Unit tests independently vary all six auxiliary bits on two partners, every pair of leg sites and both endpoint orders. Reject inconsistent conditions, active default rates and unsupported surface cluster sweeps.

### Five-type network

See [five-type serial restarts](#five-type-serial-restarts) for the
full exchange tests and the [earlier probe](reports/09c49ae179c4/README.md#five-type-experiment)
for the original release-rate mismatch. The following commands test
the forward solver and native restarts.

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/cross.pbs
qsub -v TRACE_JOB=312107.bcm11,SUITE=cross rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_cross.py target/pbs/312107.bcm11 target/cross-controls
diff -ru rust/tests/fixtures/cross target/cross-controls
cargo test --locked --offline -j1 --test coupled cross:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Replace job IDs with completed jobs. The 35 controls cover all five types, two direct captures, one shared carrier pool, two indirect contacts, four soluble pair configurations and three gated targets. Shortened horizon and output intervals are recorded per case. Forced events use separate rate changes. The full population has no join in its first ten steps. Keep the full 500-bin matrix for every PBS comparison and the full-population release test. Two-partner tests on the login node use four bins. Compare all 37 count columns, eight observables, events, bound pairs, transitions and RNG records. Resume every frame.

The C++ executable warns about an angle with a zero-length vector in the axial attachment controls. All emitted coordinates are finite. Across 385 frames, 18 printed coordinates in four controls differ by 0.000001 nm. The affected rows are stored with their permitted axes in the round files. The test first checks each difference, then substitutes only those rows to reconstruct the original serial digest. Verify the extraction script and the list in compare_short.py when updating the references.

### Box surface cluster sweep

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/cluster.pbs
qsub -v TRACE_JOB=312116.bcm11,SUITE=cluster rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_cluster.py target/pbs/312116.bcm11 target/cluster-controls
diff -ru rust/tests/fixtures/cluster target/cluster-controls
cargo test --locked --offline -j1 cluster:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Use completed job IDs. The reference checks both identical macro input trees before running one copy. In 17 cases verify 187 frames, 170 full RNG states, observables, copy numbers, bound pairs, events and 500-bin transitions. The quick tests reduce the bin count to four. The held and cycle controls have 22 coordinate components within 0.000001 nm of the reference. All other components must match exactly. The three paired retry controls require identical draws on mobile and frozen axes and apply the initiating body's reflecting offset to the other member.

In the seed 5 three-body case, step two takes the reference stream to cursor 266 with the flag off and 540 with it on. In the reference code, cluster_one_complex assigns newPair.i2 but tests an uninitialized local i2. An instrumented copy counted 32 directed visits. Serial comparison reproduces these visits and the second partner draw on each substep. Native mode counts 16 physical contacts and ends the step at cursor 266. Check that native mode restarts without divergence and rejects a different cluster setting. Unit tests also cover projected distance, fixed groups and the threshold of 30 versus 31 pairs.

### Two direct binders with competing axial sites

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/binders.pbs
qsub -v TRACE_JOB=312133.bcm11,SUITE=binders rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_binders.py target/pbs/312133.bcm11 target/binder-controls
diff -ru rust/tests/fixtures/binders target/binder-controls
cargo test --locked --offline -j1 binders:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Substitute completed job IDs. The 50 cases include the original 41, 292 and 292 explicit bodies, near-wall and separated starts, both captures and releases, bridges, symmetric contacts and every axial target. The extractor requires the intended product to persist or alternate on every step of each forced control. The Rust tests check each site balance, carrier pool, link count, four observables, frame digests, random stream cursor and restart after each step. PBS also checks the full random states and output tables.

In the four pole cases C++ warns about a vector of zero magnitude. All resulting positions are finite. Of 550 frames only the x field at zero-based trajectory rows 234 and 259 in base_fcho_cycle differs at printed precision, by 0.000001 nm. Both references are stored and the tests reconstruct the original digest after checking those fields.

### Multiple carrier sites and changing populations

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/multi_anchor.pbs
qsub -v TRACE_JOB=312144.bcm11,SUITE=multi_anchor rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_multi_anchor.py target/pbs/312144.bcm11 target/anchor-controls
diff -ru rust/tests/fixtures/multi_anchor target/anchor-controls
cargo test --locked --offline -j1 --test coupled multi_anchor:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

Substitute the actual completed job IDs. The 46 controls use seed 123 for the original random starts, fixed far and near-wall starts, and the growing population. The other cases use the seed in the name. In cluster_held10 the body has three bound sites at step 5. In cluster_partial4 one of the two sites detaches at step 9. The planar reaction list is empty during that release step. The bulk path after the last release still consumes draws. The growth case has 1, 2, 3, 5, 5, 5, 5, 5, 5, 6 and 7 bodies. Validate all 506 frames, five output tables and 460 serial random states. Restart after every step, including the variable-width frames. Check duplicate, impossible and excessive site records with a recomputed checksum.

These comparisons use a forced intrinsic on rate of 1000. In a separate stress test at 10000000 (job 312139), seed 1, the cluster model captured a second site at step 3 in Rust and step 6 in C++. The instrumented serial copy (312140) preserved the trajectory bytes. It reported a planar probability of 0.16577 at rounded relative diffusion 1.08. Rust computed 0.19054 at that diffusion. The C++ integral has an absolute tolerance of 0.00001 before multiplying by four times the planar rate. The [tolerance sweep](#cluster-growth-and-high-rates) below explains this difference for the four tested seeds. No trajectory tolerance is used for the 46 controls.

The initial probe at z = -493 placed a site below the box in the larger template at seed 123. Those supplied centers now use z = -491.5. The reference in job 312143 terminated with SIGSEGV on forced loss of the last body. The tests for removal through zero, repeated removal with growth, permanent retirement of IDs and restore of an empty population are Rust-only.

### Multi-anchor serial restarts

The [v15 evidence](reports/14afba39b3c8/README.md) can be verified from
the checkout. Add `--local` to the last command for the retained jobs.
See the [CLI example](README.md#multi-anchor-serial-restarts) for a
one-step restart with exact coordinate and RNG checks.

```bash
cargo test --locked --offline -j1 --lib single_body_release_uses -- --test-threads=1
cargo test --locked --offline -j1 --test coupled serial_anchor -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
bash rust/reports/14afba39b3c8/verify.sh
```

The short tests exercise attachment, escape, one draw between the old
and new probabilities, twelve corrupted records and rejected exports.
The PBS release suite includes the ignored triple attachment and both
partial detachments. Regenerate the six fixture pairs from completed
C++ runs in a fresh directory.

```bash
dest=$(mktemp -d)
python3 -B rust/pbs/extract_anchor_restart.py target/pbs/312144.bcm11 target/pbs/315393.bcm11 "$dest"
diff -qr rust/tests/fixtures/serial_anchor "$dest"
```

Run from the repository root. Use a matching checkout for every build.
The original controls come from [multi_anchor.pbs](#multiple-carrier-sites-and-changing-populations).
Replace the example job IDs with your own completed jobs. The extended
reference and the first 22 cases are independent. Wait for the extended
reference before submitting the two `ANCHOR_JOB` runs.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,MULTI_JOB=312144.bcm11 rust/pbs/anchor_reference.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,MULTI_JOB=312144.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,ANCHOR_JOB=315393.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,ANCHOR_JOB=315393.bcm11 rust/pbs/anchor_release.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v REVISION=$(git rev-parse HEAD) rust/pbs/validation.pbs
qsub -q kevlishvili rust/pbs/mpi.pbs
qsub -q kevlishvili rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili rust/pbs/serial_offline.pbs
```

Use each successful `five_type.pbs` job as `DIMERS_JOB`. Use the
Rayon and hybrid builds from the same source as the serial runs.
The script checks the input manifest and compares the source trees.
Allow twenty minutes per job. The example IDs below refer to completed
jobs, so submit without dependencies after checking their exit codes.

```bash
qsub -q kevlishvili -l walltime=00:20:00 -v DIMERS_JOB=315407.bcm11,RAYON_JOB=315410.bcm11,HYBRID_JOB=315411.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v DIMERS_JOB=315406.bcm11,RAYON_JOB=315410.bcm11,HYBRID_JOB=315411.bcm11 rust/pbs/assembly_types_parallel.pbs
```

Expect `imports=220 failures=0 paired=66` and
`imports=900 failures=0 paired=810` with empty `differences` files.
Check `exit=0` on every job, including both parallel jobs with 110
and 450 data rows. A zero in the last column of `paired` records a
difference between a C++ restart and uninterrupted C++. The driver
separately rejects differences between the three C++ restart paths.

### Cluster, growth and high rates

The [v15 cluster report](reports/e5cf4c2768ad/README.md) covers fixed
and growing populations, replacement, and high-rate planar capture.
Use these quick checks and the [CLI example](README.md#multi-anchor-serial-restarts)
from the repository root. The release suite on PBS also runs the
ignored triple attachment, partial release and high-rate quadrature.

```bash
cargo test --locked --offline -j1 --test coupled serial_anchor -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
bash rust/reports/e5cf4c2768ad/verify.sh
```

With the retained jobs, add `--local` to the verifier or extract the
four cluster fixture pairs into an empty directory.

```bash
dest=$(mktemp -d)
python3 -B rust/pbs/extract_anchor_restart.py --cluster target/pbs/312144.bcm11 "$dest"
diff -qr rust/tests/fixtures/serial_cluster "$dest"
```

For a fresh PBS run, substitute the job IDs from the same checkout.
Use the unmodified serial executable (311340) and the original controls
(312144). Use `CLUSTER_JOB` alone for the 23 fixed cases or include the
growth case for 24. The latter is required for the turnover check.
Run the release, MPI, Rayon, hybrid and offline jobs as in the
[preceding section](#multi-anchor-serial-restarts).

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,INCLUDE_GROWTH=1,CLUSTER_JOB=312144.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,ANCHOR_JOB=312144.bcm11 rust/pbs/anchor_rate.pbs
```

The historical stress controls in 312139 use the same four
`cluster_held` seeds and starts as 312144 with the first three
intrinsic rates set to 10000000. The probe regenerates those inputs
from the standard suite, runs the stock executable, builds a private
object and checks the stock trajectories and GSL files. It then runs
two stricter absolute and relative tolerances. After the probe (315453) succeeds,
compare against both sets of trajectories. Run the last two jobs
after successful serial (315442), Rayon (315445) and hybrid (315446)
builds with identical Rust sources.

```bash
qsub -q kevlishvili -v RATE_JOB=315453.bcm11 rust/pbs/anchor_rate_compare.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v DIMERS_JOB=315442.bcm11,RAYON_JOB=315445.bcm11,HYBRID_JOB=315446.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v DIMERS_JOB=315442.bcm11,RAYON_JOB=315445.bcm11,HYBRID_JOB=315446.bcm11 rust/pbs/anchor_turnover.pbs
```

Require 240 imports, zero failures and 216 three-way restarts for
the combined run. Check all ten post-start RNG files for each fresh
high-rate run and every remaining state after import. Compare each
turnover segment against serial, including the next unused ID and
particle list. The C++ reader cannot recover retired IDs from a
compacted file. Avoid C++ exchange when testing deletion.

### Explicit planar points with rotating adapters

```sh
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/explicit_plane.pbs
qsub -v TRACE_JOB=312162.bcm11,SUITE=explicit_plane rust/pbs/compare_mixed_body.pbs
python3 -B rust/pbs/extract_explicit_plane.py target/pbs/312162.bcm11 target/explicit-controls
diff -ru rust/tests/fixtures/explicit_plane target/explicit-controls
cargo test --locked --offline -j1 --test coupled explicit_plane:: -- --test-threads=1
qsub rust/pbs/explicit_scale.pbs
qsub rust/pbs/validation.pbs
```

Use completed job IDs. Each of the two parameter sets has 19 controls with a reduced population. Check all 418 frames, five output tables and 380 complete RNG states. For the two-body surface attachment, the three adapter targets and the two types of soluble linkage, require sustained occupancy or five complete cycles. The chain control attaches at step 1 and gains a second link at step 2. The survival control differs in the initial center by 0.296 nm. Its second link must stay absent. Restart after each step. Corrupt the stored mobility and recompute the checksum to check that the reader rejects the record.

The instrumented C++ run 312161 matched the original trajectories. In small_chain_held from the earlier probe 312160, the relative diffusion changed from 41.7695 to 14.4592. At the new separation of 1.00448 nm, the corrected probability was 0.0257108 and the draw was 0.427863. Forgetting the earlier encounter led to a spurious second link.

Job 312165 ran the scale example on one CPU. At 5,400 particles the first step took 0.100 s and had three links. At 500,400 particles it took 0.851 s and had zero links. Peak resident memory was 15,268 KiB and 471,100 KiB respectively. Each split run reproduced the entire second-step checkpoint. These single measurements exclude trajectory I/O and do not estimate the runtime of a complete production simulation.

### Cluster retries, turnover and v16 exchange

The [report and compact checks](reports/6120304655de/README.md) use
committed C++ and native fixtures. From the repository root run

```bash
cargo test --locked --offline -j1 --test coupled serial_explicit_plane -- --test-threads=1
cargo test --locked --offline -j1 --test coupled serial_anchor_simultaneous -- --test-threads=1
cargo test --locked --offline -j1 --lib multi_anchor_roll -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
bash rust/reports/6120304655de/verify.sh
```

Append `--local` to check the retained job directories. Run larger tests
on PBS. The IDs below identify the retained references and dependencies.
Substitute successful new IDs when repeating any producer. Run dependent
rows only after the producer logs end in `exit=0`.

**Restart exchange.** Use the original explicit-plane job 312162 from
the preceding section. Use a clean checkout of the solver revision
matching the release, MPI, Rayon, hybrid and offline jobs. The commands
below regenerate the two archive matrices and the ensemble.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,INCLUDE_GROWTH=1,CLUSTER_JOB=312144.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v REVISION=6120304655debb52eea1e34eefdaba2cbe9f5e5a rust/pbs/validation.pbs
qsub -q kevlishvili -l walltime=00:20:00 rust/pbs/mpi.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v REVISION=6120304655debb52eea1e34eefdaba2cbe9f5e5a rust/pbs/rayon.pbs
qsub -q kevlishvili -l walltime=00:20:00 rust/pbs/hybrid.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v REVISION=6120304655debb52eea1e34eefdaba2cbe9f5e5a rust/pbs/serial_offline.pbs
qsub -q kevlishvili -v MULTI_JOB=312144.bcm11 rust/pbs/anchor_ensemble.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,EXPLICIT_JOB=312162.bcm11 rust/pbs/five_type.pbs
```

Use `dest=$(mktemp -d)` and rebuild the small C++ fixtures with
`python3 -B rust/pbs/extract_explicit_restart.py target/pbs/312162.bcm11 "$dest"`
in an empty directory. Compare that directory with
`rust/tests/fixtures/serial_explicit`. The 38-case driver expects
one real planar point and one adapter. It checks the count and status
of every slot and every occupied endpoint, ignoring writer-specific
component numbers. It compares all ten imports per case and sends
steps 1 through 9 to the original C++ reader.

**Turnover and cross-mode replay.** Use `DIMERS_JOB` from the ensemble
for concurrent steps, from the 38-case exchange for v16 and from the
24-case exchange for short replacement and deletion. The ensemble
writes the exact input and native before/after checkpoints under
`source/`. Preserve the whitespace in `model.inp` for the native
fingerprint. Each event run compares the entire output tree and the
next native checkpoint across serial, one and four Rayon threads,
four MPI ranks and two ranks with two threads each.

```bash
qsub -q kevlishvili -v DIMERS_JOB=315541.bcm11,RAYON_JOB=315538.bcm11,HYBRID_JOB=315539.bcm11 rust/pbs/anchor_turnover.pbs
qsub -q kevlishvili -l walltime=00:20:00 -v DIMERS_JOB=315542.bcm11,RAYON_JOB=315538.bcm11,HYBRID_JOB=315539.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -v DIMERS_JOB=315535.bcm11,RAYON_JOB=315538.bcm11,HYBRID_JOB=315539.bcm11 rust/pbs/anchor_turnover.pbs
```

**Collision probes.** The base and three-body jobs instrument private
builds of the serial C++ cluster sweep and the Rust sweep. The C++
probe reads the LP64 GSL MT19937 cursor after 624 words. Use the same
reference objects as the original trajectories, including the original
compiler options. The two scans search additional geometries in Rust.
At 14 nm two initial orientations (seeds 5 and 7) must fail with
overlapping free sites. All other starts must complete.
The release replay checks stock C++, instrumented C++ and instrumented
Rust before comparing the complete Rust output directories with an
ordinary release build. A probe log alone does not establish agreement.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,CLUSTER_JOB=312116.bcm11,MULTI_JOB=312144.bcm11 rust/pbs/cluster_retry.pbs
qsub -q kevlishvili -l select=1:ncpus=4:mpiprocs=4:mem=5gb -v THREE=1,SOURCE_JOB=311340.bcm11,CLUSTER_JOB=312116.bcm11,MULTI_JOB=312144.bcm11 rust/pbs/cluster_retry.pbs
qsub -q kevlishvili -v PROBE_JOB=315512.bcm11 rust/pbs/cluster_scan.pbs
qsub -q kevlishvili -v PROBE_JOB=315512.bcm11,SCAN=three rust/pbs/cluster_scan.pbs
qsub -q kevlishvili -v BASE_JOB=315512.bcm11,THREE_JOB=315530.bcm11,BUILD_JOB=315535.bcm11,CLUSTER_JOB=312116.bcm11 rust/pbs/cluster_replay.pbs
```

For a different reference build, inspect `sweeps.tsv` first. The C++
deduplication test in `src/classes/class_Cluster.cpp` reads an
uninitialized site index. Serial comparison keeps directed visits.
Default native ordering counts each physical pair once. The tested
threshold uses ten substeps only when the list has more than 30 entries.

### Thresholds, turnover and compartment exchange

The [stage 9av report](reports/df3662f93c71/README.md) includes
per-seed counts, paired controls, threshold counts and the stock
reader failures. These quick checks run from the repository root.

```bash
bash rust/reports/df3662f93c71/verify.sh
cargo test --locked --offline -j1 --lib assembly::cluster -- --test-threads=1
cargo test --locked --offline -j1 --test coupled reversible_turnover -- --test-threads=1
cargo test --locked --offline -j1 --test coupled compartment:: -- --test-threads=1
```

The full matrix runs only on compute nodes. The examples use the
retained stock binary from 311340.bcm11 and the original trace folders
on this host. Use `SOURCE_JOB` for the binary, `TRACE_JOB` for the
compartment traces, `MULTI_JOB` for the cluster model, and `BASE_JOB`
and `THREE_JOB` for replacement instrumented traces. The threshold
job instruments a private Rust copy. The reader probe relinks a
private driver against the original objects.

```bash
qsub -q kevlishvili rust/pbs/threshold.pbs
qsub -q kevlishvili rust/pbs/reversible.pbs
qsub -q kevlishvili -v OFF_RATE=100000 rust/pbs/reversible.pbs
qsub -q kevlishvili -v OFF_RATE=1000000 rust/pbs/reversible.pbs
job=$(qsub -q kevlishvili rust/pbs/exchange.pbs)
qsub -q kevlishvili -W depend=afterok:"$job" -v EXCHANGE_JOB="$job" rust/pbs/v17_reader.pbs
qsub -q kevlishvili -W depend=afterok:"$job" -v BUILD_JOB="$job" rust/pbs/reversible_control.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,INCLUDE_GROWTH=1,CLUSTER_JOB=312144.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,EXPLICIT_JOB=312162.bcm11 rust/pbs/five_type.pbs
```

The exchange job deliberately checks stock reloads in isolated
directories with core dumps disabled. Inspect `exchange.tsv` even
when the job exits successfully. Negative return codes are stock
failures. For the historical result the verifier expects −11 on
both sides of each v17 step-1 pair. The independent reader job uses
the matching model fields and requires successful continuations.

For the release and execution modes use a clean solver checkout.
The MPI and hybrid scripts snapshot working files at job start.

```bash
rev=df3662f93c713383bc580531bc255aa5033ee94a
for test in validation rayon serial_offline; do
    qsub -q kevlishvili -l walltime=00:20:00 -v REVISION="$rev" "rust/pbs/$test.pbs"
done
for test in mpi hybrid; do
    qsub -q kevlishvili -l walltime=00:20:00 "rust/pbs/$test.pbs"
done
qstat -u "$USER"
```

### Natural collisions and TX1

From the repository root on this cluster, use the retained unmodified
reference 311340, instrumented probe 315512 and compartment trace 312172
or substitute the corresponding job IDs. See [cluster reproduction](#cluster-retries-turnover-and-v16-exchange)
and [compartment comparisons](#compartment-comparisons). Rebuilding
`reference.pbs` now archives the stock C++ tree at `8159fc9`. Probes
that relink historical objects also extract the stock driver. Keep
these separate from the new production build in `tx1.pbs`.

```bash
qsub -q kevlishvili rust/pbs/anchor_survival.pbs
qsub -q kevlishvili -v TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs
nat=$(qsub -q kevlishvili -v BASE_JOB=315512.bcm11 rust/pbs/natural.pbs)
wide=$(qsub -q kevlishvili -v WIDE_PLANE=1 rust/pbs/exchange.pbs)
qsub -q kevlishvili -W depend=afterok:"$nat":"$wide" -v NATURAL_JOB="$nat",BUILD_JOB="$wide" rust/pbs/odd_replay.pbs
qsub -q kevlishvili -W depend=afterok:"$wide" -v PLANE_JOB="$wide" rust/pbs/tx1.pbs
```

Compare both `observations.tsv` files byte for byte. In the private
trace, `sweep` stores iteration, RNG cursor, physical and carrier counts,
substeps and largest movable group. A `retry` stores the largest movable
body in the colliding pair and in the redrawn prefix. Exclude snapshot
replay windows from counts. All 16 seeds must reach 30,000 steps.
In `paired.tsv`, compare through the step after the targeted sweep and
retain the first different frame and RNG index. The script requires at
least one complete match on each side of 30. Review every other row.
The v16 job imports steps 1–3. The TX1 job builds C++ from source,
checks both transfer directions on paired archives, and requires clean
rejection of four malformed extensions and two legacy input errors.

For full validation repeat the release loop above with
`rev=7a44d4797da77651bfc360799fe91c5cec1591da`. Run the following
after the hybrid build, replacing `hyb` with its job ID. The old
baseline is the retained 9av hybrid build. Each job requires one host
with four slots, Open MPI, `/usr/bin/time` and the complete binary sets.

```bash
hyb=315639.bcm11
qsub -q kevlishvili -v HYBRID_JOB="$hyb",CHECK_ONLY=1 rust/pbs/resident_scale.pbs
for steps in 48 256; do
    qsub -q kevlishvili -v HYBRID_JOB="$hyb",BASE_JOB=315610.bcm11,STEPS="$steps" rust/pbs/resident_scale.pbs
done
bash rust/reports/7a44d4797da7/verify.sh
bash rust/reports/7a44d4797da7/verify.sh --local
```

The first command after the loop verifies portable tables and
recomputes the distributions. The second requires the original
job directories, including both uninstrumented and traced follow-up.
The [report](reports/7a44d4797da7/README.md) lists retained differences
and distinguishes the two benchmark durations.

### Compartment comparisons

Use a successful serial build for SOURCE_JOB. Wait for `exit=0` before each dependent step. Replace the IDs here when repeating the run.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/compartment.pbs
python3 -B rust/pbs/extract_compartment.py target/pbs/312172.bcm11 target/compartment-fixtures
diff -ru rust/tests/fixtures/compartment target/compartment-fixtures
qsub -v TRACE_JOB=312172.bcm11,SUITE=compartment rust/pbs/compare_mixed_body.pbs
cargo test --offline --locked -j1 --test coupled compartment:: -- --test-threads=1
qsub rust/pbs/validation.pbs
```

The population uses the original two templates. For supplied interior centers the generator shortens the long type name to `inr` in an isolated copy and checks frame zero. The 16 cases include the 100-body population, two random singletons, eight supplied singletons, one separated pair and four histories of equal-site and distinct-site binding. Held cases remain bound after step one. Cycling cases release on every even step. The release suite includes the population and checks restore at every frame.

Jobs 312172 and 312173 matched all 160 complete random states and the four non-coordinate tables. Fifteen cases matched every coordinate. In `outside3` the original center moved to x = 399.909408 nm on step two with zero entry rate and radius 400 nm. Rust reflected it to x = 400.090542 nm. The comparator checks distinct SHA-256 digests of both complete trajectories only in that case. The native test checks radial distance. Probe 312167 crashed in C++ with seed 3 and elevated rates. The native tests exercise successful entry and exit, stable identity, version checks, continuation and invalid geometry without using a crashed run as a reference.

### Explicit template mapping

Run `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/mapped.pbs` with a successful serial build ID. After successful completion use its ID in `qsub -v TRACE_JOB=312176.bcm11,SUITE=mapped rust/pbs/compare_mixed_body.pbs`. Jobs 312176 and 312178 compared four two-body cases. In isolated folders C++ reads conventional sibling names and Rust reads a separate path for the missing file. All five tables and the 40 complete random states matched.

For each of `radius_random`, `radius_wall`, `plane_random` and `plane_wall`, copy the reference case's `cpp.trace` to `rust/tests/fixtures/mapped/CASE.trace` to regenerate fixtures. Run `cargo test -j1 --offline --locked --test coupled mapped:: -- --test-threads=1`. These tests also restore with a conventional sibling, reject changed content, check CLI errors and verify the incompatible release rates in the parent macro input. The default inventory still reports four missing paths.

### Rigid bulk population controls

Run the following commands from the repository root. Substitute completed job IDs. Check for `exit=0` before reading reference output.

```bash
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/bulk_population.pbs
python3 -B rust/pbs/extract_bulk_population.py target/pbs/312183.bcm11 target/bulk-refs
diff -ru rust/tests/fixtures/bulk_population target/bulk-refs
qsub -v TRACE_JOB=312183.bcm11,SUITE=bulk_population rust/pbs/compare_mixed_body.pbs
cargo test -j1 --locked --offline --lib --test coupled population:: -- --test-threads=1
```

Each type has random, separated, growing, held and alternating cases. Growth changes the population from two to three or twelve. The paired release case exposes another pair of sites 0.919801 nm apart immediately after separation. Restore the snapshot on each frame, including these releases. Negative tests remove or forge the released endpoints and recompute the checksum. Separate native tests cover an initially empty system, a sink removing the last monomer, deletion before a bound pair, gapped IDs and transaction rollback at ID exhaustion.

Probe 312182 with accelerated removal from 12 bodies crashed in C++ after the first step. It supplies no passing fixture. The short serial controls with a sink do not validate an actual deletion against C++.

### Conditional geometry with rate-only declarations

Run `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/fallback.pbs`. After success use `python3 -B rust/pbs/extract_fallback.py target/pbs/312193.bcm11 target/fallback-refs` to regenerate the ten short cases. Compare with `rust/tests/fixtures/fallback` and run `qsub -v TRACE_JOB=312193.bcm11,SUITE=fallback rust/pbs/compare_mixed_body.pbs`. Substitute the new job IDs. Tests run under `cargo test -j1 --offline --locked --lib --test coupled -- fallback:: rate_only_rows mapped:: --test-threads=1`.

The parent macro input with a supplied template uses incompatible release rates. The reference stores 10.001708 and 11.018050 for the first family. The script checks this conflict and verifies that the saved geometry comes from the active rule. The positive controls use the sibling macro example's rate-only values for the conflicting families. Controls exercise active, inactive and matching-angle versions of all three targets. The second active target binds on step two. The three matched controls must have identical traces to their active counterparts. Jobs 312193 and 312194 matched all five tables and 100 complete random states. The unit test checks 27 converted encounter rates, including the factor of two for symmetric sites.

### State changes at an explicit plane

Run `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/state_plane.pbs`. Use the resulting successful reference ID in `python3 -B rust/pbs/extract_state_plane.py target/pbs/312199.bcm11 target/state-refs` and `qsub -v TRACE_JOB=312199.bcm11,SUITE=state_plane rust/pbs/compare_mixed_body.pbs`. Compare regenerated fixtures with `rust/tests/fixtures/state_plane`. Run `cargo test -j1 --offline --locked --test coupled state_plane:: -- --test-threads=1` for quick tests. The release job includes the original population.

Jobs 312199 and 312200 cover twelve cases with 132 matching trajectory frames, 120 complete random states and all five output tables. They include ordinary and forced collisions, activation of each of three separate arms, the fourth type's persistent bond, a planar bind/release cycle and the full initial population. Check all free-site balances, the number of bound species and the conversion observable at each frame. Forged states with corrected checksums must fail before continuation. No long-run statistical claim follows from ten steps.

### Two independent rigid sources

Generate the eight short references using `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/two_sources.pbs`. Substitute the successful job ID in `python3 -B rust/pbs/extract_two_sources.py target/pbs/312206.bcm11 target/two-sources-refs` and `qsub -v TRACE_JOB=312206.bcm11,SUITE=two_sources rust/pbs/compare_mixed_body.pbs`. Compare the extracted files with `rust/tests/fixtures/two_sources`. The quick command is `cargo test -j1 --offline --locked --test coupled two_sources:: -- --test-threads=1`.

Jobs 312206 and 312208 matched 88 frames, 80 complete random states and five output tables. The near-wall case ends at cursor 360 compared with 316 for the distant pair. Single-source controls end with counts (3, 1) and (1, 3). The joint control ends with (4, 8). Two more cases bind different types at equal and distinct site indices. An earlier trial with overlapping centers was discarded. Checkpoint tests include a wrong version and forged particle types with recomputed checksums.

### Rotating spherical bodies

Run `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/rotate_sphere.pbs`. Substitute the successful reference ID in `python3 -B rust/pbs/extract_rotate_sphere.py target/pbs/312216.bcm11 target/rotating-refs` and `qsub -v TRACE_JOB=312216.bcm11,SUITE=rotate_sphere rust/pbs/compare_mixed_body.pbs`. Compare regenerated fixtures against `rust/tests/fixtures/rotate_sphere`. Use `cargo test --locked --offline -j1 --lib --test coupled -- rotate_sphere:: rotating_sphere_preserves --test-threads=1` for quick checks. Submit the two 200-body cases through validation.pbs.

Jobs 312216 and 312219 matched nine cases, all 99 frames, 90 full random states and five tables. The two serial placement controls capture on step six. The release control loses the anchor on step seven. In the equal-index dimer, C++ leaves an initial omega near -0.000040 radians unchanged under the 0.0001-radian check around zero. Keep exact frame digests for that case. Test every checkpoint boundary, reject changed site geometry with a valid checksum, and verify the numbers of free sites, links and surface contacts. The native component test captures a dimer at either end and checks bond and shape invariants through twenty surface moves.

### Distributed independent motion

Run `cargo test -j1 --locked --offline --lib distributed:: -- --test-threads=1` for partition and packet tests. The in-memory exchange checks the local bytes of each rank against independently propagated serial poses, including empty ranks, migrating particles and uneven cell counts. Damage cases cover missing and extra ranks, truncation, extra bytes, checksums, version, fingerprint, iteration, rank, type, particle ID, site count, nonfinite values and wall violations. The pre-step snapshot must survive every failure.

Run `qsub rust/pbs/mpi.pbs` for real MPI. Inspect [the MPI guide](mpi/README.md) for prerequisites. The job compares all serial and parallel files recursively at one, two and four ranks on twenty-one inputs. It then stops two ranks after step three, resumes on four and compares the full suffix to a serial continuation and the final checkpoint to uninterrupted serial execution. The cases cover free rigid bodies, population growth, zero rates, vacant slot reuse, spherical motion, supplied wall positions, state changes, creation and removal. Three extra controls use linked pairs spanning two slabs in a box and a sphere, and a three-body ring in a box. Compare each snapshot, site orientation, coordinate, topology and count table across rank counts. Two expected failures must terminate before the timeout. Inconsistent seeds must fail before creating any output and an existing output directory must stop the whole group.

Four interacting controls cover reversible points, removal of a bound parent, a cyclic assembly and a symmetric trimer. Five four-rank CSV comparisons exercise the initial site search. Unit tests in `distributed/contacts.rs` check ownership at the cutoff, extended arms, broad halos, storage reordering, stale sites after motion and invalid packets. These checks use the serial Rust solver as the reference.

The three surface cases cover a flat surface with one body, the same geometry with 200 bodies and a spherical release cycle. The library test reconstructs the expected four rank packets from each serial step and compares each rank's full restart including its RNG state. Both single-body cases must detach and recapture.

The shared CLI tests compare single-copy stdout across ranks for inspection, an explicit template and a historical copy count. They compare four additional output trees for a historical model, a schedule change, a serial C++ export and a continuation from that export and RNG file. Unsupported C++ export must fail without a new output directory. Argument consensus is checked even if one rank requests help. A byte length precedes each argument to avoid ambiguous concatenation.

### C++ MPI reference

Submit `qsub rust/pbs/mpi_reference.pbs` from the checkout. The job builds the MPI target from commit 8159fc9 in a private directory, then both Rust binaries. It runs the same state-only model at seed 123. C++ MPI includes iteration nItr, so nItr is 40 for C++ MPI and 41 for Rust. Both execute 40 updates. No C++ sources are patched. The serial Rust output tree must match each Rust MPI tree byte for byte. The Python check requires identical initial XYZ files, nine sample times, matching rank sums and merged C++ count files, and 108 bodies in every serial Rust count and histogram sample. It prints cross-engine differences. A successful job means the comparison completed.

PBS 312245 reproduced the baseline from 312242. The merged C++ state rows matched Rust in 4/9 samples with one rank, 9/9 with two and 1/9 with four. On four ranks the sum increased from 108 to 110 at step 5 and to 124 at step 40. The sum of the separate rank files and the histogram agree with this increase. This model has no birth or removal rules. The source of the increase remains open. Results from a single seed cannot establish statistical equivalence.

### Worker memory and routing

The MPI regression repeats eleven independent cases, three fixed-link cases and three isolated surface cases with `--local-motion` on four ranks from scratch and two ranks from the replicated prefix. It checks both trees against serial output and rejects an interacting input before any output. The library loopback test checks every step against serial with eight partitions. The linked controls cover a three-member ring, two pairs sharing their jobs with a free particle, migrations, reflection in a sphere and partitioned output. The surface controls include a 200-particle plane, repeated planar capture and a spherical rod. Local and replicated runs use the same coordinates. A damaged reply is injected at every step of the two single-body tests, including steps with no active motion. Resealed packets exercise empty, oversized and unordered member lists, repeated identifiers and incorrect owner coordinates. Damaged replies must leave time, geometry and random state unchanged. Malformed request tests cover the cutoff between records, a wrong destination or step, an invalid type, an impossible record count, a body on the wrong side of the partition and nonfinite proposals.

Submit `qsub rust/pbs/mpi_memory.pbs` to time serial, replicated and worker-local motion in release mode on the same PBS node. Each uses 50,000 independent bodies for 80 updates at seed 123. GNU time records maximum resident memory in KiB and elapsed seconds for each process, including startup and output. Record zero is also the writer. The job compares every output file to serial. One run measures this input and host only.

In job 312252 the original local mode initialized the entire population before releasing it. Serial used 18,288 KiB and 1.05 s. Replicated ranks used 38,072–38,440 KiB and up to 3.09 s. Local motion used 48,036 KiB on the writer and 28,388–29,404 KiB on workers, taking up to 4.24 s. All outputs matched. The extra routing and writer work outweighed the reduced worker memory for this case.

After moving initialization to the writer, 312258 measured 18,272 KiB and 1.08 s for serial, 38,900–39,148 KiB and up to 3.18 s for replicated motion, and 48,236 KiB for the writer with 17,580–17,760 KiB for workers in local mode, up to 4.06 s. Each comparison within a job used a single node. Timing across jobs may also reflect node differences. The worker CLI unit test uses an absent restart path and intentionally changes the model, target and start report.

### Ensemble comparison and partitioned output

Add `-v ENSEMBLE=1` before `rust/pbs/mpi_reference.pbs` in the qsub command to repeat 16 seeds, 201 through 216. This uses the two switching rates in the short state regression in the original 108-body box. Odd seeds use local motion and even seeds use replicated motion. All Rust MPI trees must exactly match serial Rust. The job stores per-seed rows in `ensemble/summary.csv`. Each row includes total population, second-state count, first sampled population error if any, and number of inconsistent histogram frames. The reported standard error is the sample standard deviation of final second-state counts divided by four.

In job 312261 Rust conserved 108 particles and matched every file across all 48 MPI runs. The C++ MPI population changed in 15 of 16 four-rank histories and in none of the one- or two-rank histories. Final second-state means and standard errors were 44.69 ± 1.29 in Rust and 45.44 ± 1.27, 46.56 ± 1.54 and 45.88 ± 1.52 with one, two and four C++ ranks. These are descriptive results. Differences in total population complicate the four-rank comparison.

The normal MPI job runs an additional four-rank output check per case. The Python reader adds each count column and histogram composition, checks timestamps, compares all standard files, checks CIF IDs across partitions, and compares the first and last emitted coordinates to XYZ within rounding. The C++ reference job compares initial one-rank CIF rows by particle ID and site, ignoring the order of output rows.

### Downstream reader

Run `cargo test -j1 --offline --locked --test data -- --test-threads=1`. The integration tests invoke the installed-style commands, including malformed files, mixed line endings, repeated decimal times, incorrect column counts, arithmetic overflow, missing ranks and ID migration. One test generates a short trajectory with the simulator and compares exact composition counts with a product column. The MPI job also requires Rust-reduced rank counts and normalized histograms to match the global samples, and parses all CIF and XYZ controls.

### MPI ownership diagnostic

Submit `qsub -v SOURCE_JOB=312263.bcm11 rust/pbs/mpi_ownership.pbs`, substituting any successful original MPI reference job. The script uses its unchanged binary and short model. It enables CIF output every step and checks that the count table still matches the uninstrumented run. Each rank count has an `ownership.csv` with every missing or repeated ID and the corresponding rank and position.

In job 312279 all 108 IDs were present. At step one, ID 65 appeared on ranks 1 and 2 and ID 77 appeared on ranks 2 and 3. Their reported coordinates differed. At step 40, 16 IDs occurred twice across ranks, accounting for all 124 reported centers. This establishes a duplicate ownership problem in the original output. The cause inside the C++ exchange remains unconfirmed. The Rust reader rejects the second occurrence of ID 65. The one- and two-rank files each contain 4,428 valid centers across 41 frames.

### Independent planar controls

Submit `qsub -v SOURCE_JOB=311146.bcm11 rust/pbs/flat_free.pbs` or supply a successful serial reference job with the unmodified binary. Job 312274 captured free motion, state changes and a point near two walls. Each uses seed 123. Compare each `CASE/cpp.trace` against `rust/tests/fixtures/flat_free/CASE.trace`. The traces contain the full count row, FNV hash of the XYZ frame and MT19937 cursor after each step. The integration test restores a native checkpoint after every update. The MPI suite includes both state changes and wall reflection.

The flat reference job now checks both directions of the serial bridge. It compares each 5,000-byte RNG state, resumes step five from C++ in Rust and vice versa, and checks the native final snapshot or the C++ trajectory suffix, count rows and final random state. Job 312283 passed all three models. For the integration test, `states-5.txt` is the original state-switching step-five restart with trailing whitespace removed and `states-5.bin` is the matching unmodified GSL stream. The import test checks every native field and rejects changed geometry flags, population, off-plane sites and an inconsistent singleton center. C++ recomputes the redundant center by mass weighting. We permit eight machine epsilons times the larger of one and the absolute coordinate in that field. The site and actual particle coordinates must agree exactly.

### Consecutive output segments

Run `cargo test -j1 --locked --offline --test data -- --test-threads=1` for small reader cases. The three-segment control splits one trajectory at iterations 3 and 5. Each joined count table, histogram and XYZ must reproduce the corresponding continuous file byte for byte. The tests cover repeated printed times, zero populations, changing frames, schema changes, incomplete records, mismatched overlaps, decreasing times and repeated files.

The MPI regression joins all 21 output sets across a two-to-four rank restart at step 3. For the four rigid fixtures with a table period of 5, the split adds one intermediate table observation. The test removes just that extra observation before comparing with continuous output. The tool itself keeps it. The trajectory interval is one step in these controls.

### Local package verification

Jobs 312324 and 312325 built the serial and Open MPI archives at revision `7def846` on Linux x86-64. Both jobs used a Git archive of the recorded sources. Each checked the source hashes after compilation, extracted the archive into a separate directory, verified all files before and after execution, and compared a 3+7 step continuation with 10 uninterrupted steps. The MPI job compared the two-rank continuation directory recursively with the serial suffix. The final archive hashes are next to each archive under the job directory. See the [local release archive guide](README.md#local-release-archives) for commands. The build leaves other binaries and system directories unchanged.

### Optimized serial comparison

Submit `qsub rust/pbs/benchmark.pbs`. This builds the serial C++ baseline `8159fc9` with GCC -O3, and Rust from HEAD at job start in Cargo release mode. It records the revisions, compiler versions, binary hashes, hostname and input sources. Runs alternate which engine goes first. They include startup, initial placement, simulation and each engine's normal output. File sets and sizes differ. Use `comparison/results.csv` and `points/results.csv` in the job directory for individual timings, memory measurements and equality flags. The median wall times include process launch. The peak figures are the maximum observed resident set per engine from GNU time.

The pilot 312326 built Rust `7def846` and C++ on n079. The 50,000-point C++ case exceeded 120 seconds, so the paired independent benchmark now uses 5,000 points. That earlier timeout supplies no complete timing. Jobs 312327 and 312328 reused the two verified executables on n079. The second run removed the delay from Python's timed process polling for the short pair cases. Both use the same limits with an external timeout in the final scripts.

| Job 312328 | Runs per engine | C++ median s | Rust median s | C++ peak KiB | Rust peak KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reversible point pairs, 64 particles, 500 steps | 24 | 0.0614 | 0.1310 | 5120 | 3072 |
| Independent state changes, 5,000 particles, 80 steps | 6 | 4.0056 | 0.1374 | 10560 | 4096 |

All 24 paired count series agreed. For all six independent seeds the count tables, initial and final XYZ coordinate rows and full terminal RNG files matched. Rust was faster on the independent runs and slower on the short pair runs. The independent test includes placement, so this comparison cannot isolate per-step cost. These measurements apply to the stated node and workloads only.

### Contact search with local worker data

Run `cargo test -j1 --locked --offline --lib distributed -- --test-threads=1` to test simulated exchanges. Check inclusive cutoffs, reversed storage order, changes of ownership, stale requests, invalid site IDs, corrupt lengths and checksums, empty work and rollback after a damaged response. The local worker tests use the same packet decoder as the MPI executable.

Run `qsub rust/pbs/mpi.pbs` for Open MPI. The point pair, bound-parent, hexamer and homotrimer controls each use `--local-contacts` at 1, 2 and 4 ranks and resume at 2 ranks after a replicated prefix. Each full directory must match native serial output. The point and hexamer cases also exercise partitioned tables and CIF. A negative launch must reject independent state updates before output without hanging. See the [MPI guide](mpi/README.md#contact-searches-with-local-worker-data) for the message formats and memory limits.

### Point search crossover

Submit `qsub rust/pbs/point_search.pbs` from the repository root. The job builds the grid version from `aac7193` and the working tree in separate directories. Each case runs 500 steps at fixed number density with seeds 1 through 4, alternating executable order. The job compares entire output directories, including restart state, then records elapsed times and peak resident memory in `results.csv`. The unit tests separately cover empty and singleton inputs, the boundary at 128, reordered sites, component exclusion and exact cutoff distances.

Job 312335 on n079 produced 28 identical pairs of directories. Medians include process startup, placement and output.

| Points | Grid (s) | Current (s) | Maximum KiB for each version |
| ---: | ---: | ---: | ---: |
| 16 | 0.0396 | 0.0228 | 2560 |
| 32 | 0.0677 | 0.0305 | 3072 |
| 64 | 0.1258 | 0.0503 | 3072 |
| 96 | 0.1848 | 0.0728 | 3072 |
| 128 | 0.2581 | 0.0979 | 3072 |
| 130 | 0.2545 | 0.2491 | 3072 |
| 256 | 0.5059 | 0.5056 | 3584 |

The last two rows use the grid in both versions. The cutoff bounds quadratic work. These data do not determine the optimal cutoff on every system. Pilot 312332 repeated the 64-point comparison with the optimized C++ binary from 312326, across 24 seeds. The median was 0.0575 s for C++ and 0.0483 s for Rust, with peak memory 5120 and 3072 KiB. All count histories agreed across engines. Rust output was byte-identical to the grid run from 312328.

### Complete template directories

The two lightweight `template_directory` tests cover missing members with valid siblings, incorrect declarations, empty and invalid directories, conflicting flags, identical restart identity after relocation and rejection after a template edit. The ignored `cross::explicit_directory_reproduces_the_colocated_control` first checks both historical inputs byte for byte. It then compares snapshots at each step of the shortened 292-particle control and switches to a checkpoint from the colocated run after step four. Use `qsub rust/pbs/validation.pbs` for this population. The MPI job compares the full output of a separate three-step case using the same explicit directory on four ranks.

### Merged CIF frames

Run `cargo test --locked --offline -j1 --test data -- --test-threads=1` for the reader regression. The merge tests include nonsequential IDs, differently sized particles, an intervening empty rank, an empty frame and a partial unrelated iteration. Invalid frames must fail before writing any bytes. The MPI regression uses an independent Python reader to compare all merged coordinates, site order and stable IDs to the rank files at each reported iteration. It also requires the merged one-rank center table to match the table read directly from the original ranks.

### All validation inputs at original population sizes

From the repository root run `qsub rust/pbs/suite.pbs`. The job takes one four-core PBS chunk. It copies the Rust sources, MPI wrapper, inventory, original validation inputs and template files to a private directory, records a SHA-256 manifest, and builds offline release binaries. It reads the 23 non-backup entries in `rust/tests/fixtures/inventory/validation.tsv`. Each input keeps its own parameters and full starting population. Only the output path, seed (123) and stopping iteration are supplied.

1. Run serial and four-rank local workers to iteration ten. Compare all output files recursively.
2. Write a replicated two-rank checkpoint at iteration three. Resume in serial and with four local workers to iteration ten. Compare every suffix file recursively.
3. Compare the final native checkpoint and final coordinates with the uninterrupted serial run.

Four models use local motion. The other nineteen use local contact searches. Each process launch has a 90-second limit. A failed comparison records a nonzero code and the job continues with the next model. Inspect `target/pbs/JOB_ID/results.tsv` and `results/INDEX/commands.log` inside the job directory. The job checks the manifest again before reporting totals.

Job 312359 passed all 23 cases with the sources in `bfc422e`. This covers short serial, MPI and restart behavior. It does not establish long-time statistics, full-duration feasibility, or agreement with C++ for every input.

### Explicit plane pair restarts

Use the completed serial build and the planar and mixed reference directories described above. Substitute actual PBS IDs when regenerating the sources. The geometry and population cases are separate one-core jobs.

```bash
qsub -v SOURCE_JOB=311340.bcm11,PLANAR_JOB=311578.bcm11,MIXED_JOB=311582.bcm11 rust/pbs/plane_bridge.pbs
qsub -v SOURCE_JOB=311340.bcm11,PLANAR_JOB=311578.bcm11,MIXED_JOB=311582.bcm11,POPULATION=1 rust/pbs/plane_bridge.pbs
```

The first job reads the two-particle cycles. The planar seed is 1 and the mixed seed is 123. The population job reads 1,600 planar particles and 3,850 mixed particles, both with seed 123. For each model the ten numbered GSL states must match a fresh Rust run. Resume each original text and RNG pair in Rust and compare terminal XYZ and RNG bytes. For the two-particle cycles also resume C++ twice from bound step 9 and free step 8, once using its own files and once using Rust exports. Compare trajectories, counts, bound pairs, counters and final RNG. C++ may spend several minutes regenerating the radial table. Use PBS even for these two particles.

The tracked `serial_plane_pairs/{plane,mixed}-{1,2}.{txt,bin}` fixtures are byte copies of the cycle files `RESTARTS/restartN.dat` and `RESTARTS/rng_stateN` from 311578 and 311582. Treat the text as binary because the blank state label is a zero byte. The small tests check both directions, all ten Rust exports, an active encounter with a custom length, and rejection of corrupted flags, mobility, conversion length, counters and probabilities. The MPI regression compares each original step-one import and subsequent export across serial, four replicated ranks and two local contact workers.

The 120-row planar quadrature sample misses some larger discrepancies. Job 312365 failed the initial planar import while all mixed imports passed. The diagnostic in 312366 compared 559 of 583 encounter records at matching distances. Some records consumed by capture are absent from Rust. The maximum absolute difference in association probability after dividing out the respective weights was 7.133e-5, at step 8 for IDs 377 and 910. At step 2 the original survival for IDs 119 and 1370 was 1.000000112946531. Rust keeps its own reconstructed probability. See [the reader bounds](README.md#planar-and-mixed-pair-checkpoints). The population job repeats the diagnostic with `plane_history.py`. These observations concern the reference models and are not a general error guarantee.

### Extracted planar example

Both package variants include `example/plane`, with the explicit pair input, both templates and the original step-one text and RNG. The job re-exports after step four and compares all remaining files after continuing from the native and serial formats. It compares final native state against the unsplit run. For the MPI variant, the same import runs on two local contact workers with partitioned output. Compare the global checksums and merge the first frame. Require both particles and compare the center table to the two original rank files. Repeat the archive's inner integrity check after running the examples.

### Secondary inventory execution

The [candidate input register](reports/9va/inputs.tsv) gives the actual checked steps and loading choices. [374504](reports/9acd/README.md) verified the 66 split headers from 373683, including the single step starting at zero. Preserve the two blocked entries and the historical results.

Use `qsub rust/pbs/secondary.pbs`. Each of the 68 rows of `other.tsv` has a private directory, a 150-second timeout and an entry in `results.tsv`. The Rust example uses seed 123 and the input's own population and schedule. It saves a native checkpoint and compares the exact next snapshot after restoration with uninterrupted execution. A model scheduled for one update is saved at iteration zero. Otherwise the split is after the first update. For an addition, execute one base step before applying the add file, then perform the split check on the expanded state. The example skips trajectory files to bound disk usage.

Job 312373 exposed the one-step limit in the historical cooperative flat input. Job 312374 respected that limit and checked the full inventory. All 66 runnable entries passed, with 65 two-update checks and one single-update check. The largest population was 500,400. The other two rows passed their diagnostic tests and did not start simulations.

| Entries | Resolution |
| ---: | --- |
| 55 | Fresh input and sibling templates |
| 5 | Add file with the adjacent base model |
| 2 | Historical single-type inputs with eight copies selected for this test |
| 2 | Explicit local templates A_R50 and A_R65 |
| 1 | Explicit pip2 file from the macro directory |
| 1 | Complete test template directory for parmscross |
| 1 | Blocked by conflicting product release rates after resolving the missing template |
| 1 | Rate-only continuation with no matching fresh model |

The explicit selections are test choices. The original input files and default diagnostics are unchanged. This bounded run checks initialization and native restart reproducibility. It makes no statement about equilibria or long-duration agreement with C++.

### Resident motion

The Rust unit tests replay routing independently from serial poses for 30 steps on eight simulated slabs. Include a jump over multiple slab boundaries, empty owners, damaged checksums, wrong message phase, incomplete frames, duplicate members, reordered initial IDs and unequal output schedules. The real MPI job compares six models with `--resident-motion` on 1, 2 and 4 ranks plus a continuation on four ranks from a replicated two-rank checkpoint. It checks rank output and staggered frame intervals separately.

Submit `qsub rust/pbs/mpi_memory.pbs` for the benchmark. On n069, 312378 ran 50,000 independent particles for 80 steps. Every serial file and MPI output matched. Maximum RSS is per process. Times include startup and output, measured once per configuration.

| Mode | Seconds | Rank zero KiB | Other ranks KiB |
| --- | ---: | ---: | ---: |
| Serial | 1.06 | 17100 | |
| Replicated MPI | 2.81 | 38496 | 37056–37972 |
| Local motion | 3.69 | 47196 | 17148–17988 |
| Resident motion | 1.61 | 35720 | 17764–19028 |

Frequent output can remove the benefit of keeping poses local. The benchmark does not establish scaling beyond this single host.

The fixed-link extension repeats the migration replay with two pairs and a ring, verifies complete membership, and rejects corrupted membership or diffusion records. Real MPI adds those box cases and a sphere, each with 1, 2 and 4 ranks and a continuation, plus a second staggered-output test with two linked pairs. The ring uses rank output. A repeat of the independent 50,000-particle benchmark after adding fixed links (312383) again produced identical files. Elapsed times in the same order as the table were 1.06, 3.14, 3.76 and 2.15 seconds. Resident motion used 35,604 KiB on the writer and 18,432 to 19,408 KiB on workers. These two observations show run-to-run variation.

### Resident motion with variable populations

Job 312384 exercised 14 resident cases at one, two and four ranks and
four-rank continuation from a two-rank checkpoint. These include empty,
growth, destruction, replacement and slot reuse. The sparse reuse test
writes tables every four updates, coordinates every five and numbered
checkpoints every three. It compares the whole directory including C++
export with serial Rust. The same job rejects resident execution for
unsupported interacting models. Eight-way in-process tests check replay
of slot order, removal order, stable IDs, migration and the random stream.
312385 repeated all 23 short original validation cases. 312386 repeated
the secondary inventory with 66 split runs and two expected diagnostics.
These comparisons test Rust execution modes and restart consistency.

### System information

`cargo test --locked --offline -j1 --test system` checks stable reciprocal
links, masses, radii, diffusion, labels, an empty population and read-only
output. A seven-step segment with timeWrite=5 emits 0, 5 and 7. Continuing
from a plain checkpoint at 7 through 10 emits 7 and 10. The MPI suite
enables the same report on linked, stateful, population, implicit, point
and assembly models. It compares complete directories across rank counts.

### Diagnostic selection

Run `qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/diagnostics.pbs` with a
successful serial reference build. Job 313003 tested no flags, each flag
and both together on a point pair, one implicit surface, two rigid bodies
and a surface network. All 16 cases matched the C++ coordinate and count
fields and 160 numbered GSL states. The comparison checks and removes the
C++ duplicate final frame and count row. The release suite checks the
ordinary scan stopping point, zero first probability, native restart flag
identity and surface occupancy. The MPI suite compares forced runs for
points, implicit sites and rigid assemblies in replicated and worker modes.

### Several independent point types

Run `qsub -v SOURCE_JOB=311340.bcm11,SPHERE_JOB=311739.bcm11 rust/pbs/point_types.pbs`.
Job 313010 compares a free stateless population, three types in two
template orders, and spheres with radii 25 and 100 nm. The middle type
has no named states. The last type starts at absolute index 3 and uses
local indices 0 and 1. All fresh trajectory and count fields matched,
as did 50 numbered random states and terminal coordinates and streams
after all 50 imports. C++ also ran from both engines' iteration 5 exports
and produced matching coordinates, counts and random states in each case.
The CLI accepts the baseline's unused `-v` and `-vv` flags.

Box cases use the original serial program. Both sphere sizes reproduce
the C++ frame-zero crash with the original binary (313006 and 313007).
The fault at 0x40bbb0 of that particular binary in 313008 is the
RS3Dvect lookup in EXEs/nerdss.cpp after propagation. The sphere controls
use the same guarded main as the independent sphere tests above. No C++
files in the source tree were changed. The Rust-only integration test
also rejects corruption of template and live particle species numbers.

### Spherical population checkpoints

`qsub -v SPHERE_JOB=311739.bcm11 rust/pbs/sphere_population.pbs` uses
the guarded no-surface C++ executable and the ten-step creation and
six-step removal traces from the independent sphere probes. Job 313019
matched all 16 imports, including the final coordinates and random states.
Both the original and the exported step 2 and step 5 pairs were read by
C++ and compared with uninterrupted Rust. Every continuation matched the
count rows, coordinates and final GSL stream. The check also verifies
the extra C++ endpoint and the exact XYZ overcount of two rows after the
missed removal at step 5. Exporting at step 5 corrects that header.
Transition files match after accounting for the extra C++ endpoint.

The integration target `gsl` reloads each numbered Rust export for the
two models and a zero-population case. It compares subsequent C++ exports,
coordinates and GSL, including slot reuse. A separate test uses a transition
period of four steps and checks the period in the exported text.

### Extracted diagnostic and population examples

Run both variants of `rust/pbs/package.pbs` on the intended commit.
The package job reads HEAD when it starts. In addition to the point
pair, planar example and reader checks, each extracted archive runs
the independent state and slot reuse examples with diagnostics. It
resumes from the exported step 3 pair and compares final coordinates,
GSL and the final text checkpoint. The MPI archive repeats both full
runs with two resident workers and compares all files recursively.

### Labeled point pair checkpoints

Repeat the point types job with the two reference IDs above. It also
runs seven labeled controls. These cover different labels of one type,
identical labels at state zero or one, two products sharing a template,
a weak unbound encounter, opposite particle order and a labeled type
binding a stateless type. In each case compare the fresh coordinates
and counts, all ten numbered random states, native continuation from
all ten C++ checkpoints and serial C++ continuation from both sources
at steps 1, 2 and 5. All labeled cases use the unmodified serial binary.

The two files `labeled_pair/bound.{txt,bin}` are the raw
`cycle/RESTARTS/{restart1.dat,rng_state1}` from 313025. Keep the files
together. The Rust tests compare continuation through release, reject
altered partner, rule, label and state indices and reject the wrong
endpoint in the dissociation list. MPI tests resume the same pair with
four ranks in replicated and local contact modes.

### Rate updates on labeled points

After the point types job, submit
`qsub -v SOURCE_JOB=311340.bcm11,POINT_JOB=313027.bcm11 rust/pbs/labeled_rates.pbs`.
Job 313030 covered six labeled reactions, including a weak unbound
encounter, a second available product and a stateless partner. Each
case resumes the C++ step 1 checkpoint with new rates. The remaining
nine random states, XYZ frames and count rows match the serial update.
C++ also resumes Rust exports at steps 2 and 5. The `rate_restart`
integration test checks native v4 to v13 continuation and model identity,
checks all intermediate exports, and rejects a mismatched reactant label.

### Coupled point restart exchange

The point types job now includes 25 cases. Job 313056 compared all
fresh frames and counts, 250 C++ imports into Rust and 75 C++ reloads
against control continuations. The 13 coupled controls include both
orders of the two states, zero, certain and intermediate chances of a
change, free transitions, two products and population controls. The
reader checks the coupled transition on both forward and reverse records
and the following state declaration. The Rust tests cover altered
indices, labels, chances, free rates and native continuation. The MPI
suite resumes an exported step 1 pair with local contact searches.

### Independent rigid restarts

Use the [multiple-type job](#several-independent-point-types). The
rigid-box and rigid-sphere cases exercise four rotating two-site bodies
and one axial body with a different mass. The small original geometries
failed in C++ during initialization (313057). Use a 200 nm cube and a
100 nm radius sphere (313058). The box uses unmodified serial C++ and
the sphere uses the documented implicit table guard. The files in
`tests/fixtures/rigid/serial` are the box iteration 1 text and GSL
state from 313088 at seed 123. Preserve NUL labels and trailing spaces.

The native tests check the trajectory suffix, final coordinates and
random stream after importing that file or any numbered Rust export.
Damaged free lists, group membership, template maps, nonfinite offsets,
deformation and a reflected noncoplanar frame must fail. Template
diffusion is checked exactly. Allow 16 machine epsilons scaled by
max(1, absolute value) on redundant singleton center and diffusion
values because C++ recomputes these through mass and drag arithmetic.
Run `qsub rust/pbs/mpi.pbs` for four-rank replicated and resident
continuation comparisons including exported files and system info.

For just the seven independent rigid cases use
`qsub -v RIGID_ONLY=1,SOURCE_JOB=311340.bcm11,SPHERE_JOB=311739.bcm11 rust/pbs/point_types.pbs`.
Five controls add state labels. They cover labels on the first site,
second site or both, inert labels and the two-site case in a sphere.
B starts at index 4 when both A sites have two states. Each numbered
import must reproduce final printed coordinates and random state.
C++ reads both writers' files at steps 1, 2 and 5. Compare trajectories,
counts and streams from the two continuations. Job 313135 supplied the
raw files in `tests/fixtures/rigid/labeled` from rigid-state-both at step 1.
Check local site, global species and label together, as well as reaction
rates, endpoints, ordering and template references. The same controls
exercise resident motion in the MPI suite. The negative MPI export test
uses a linked group since the independent rigid case can now export.

### Checking a committed candidate

The default validation job snapshots working files, including untracked
fixtures. Before distributing a build, also run the release suite from
Git. The clean snapshot tests that the referenced inputs, expected
coordinates and binary fixtures are all tracked. This catches files
hidden by rules such as the top-level `*.xyz` exclusion. Eight reference
frames in the axial, slab and surface network tests need explicit exceptions.

```bash
rev=$(git rev-parse HEAD)
qsub -v REVISION="$rev" rust/pbs/validation.pbs
qsub rust/pbs/mpi.pbs
qsub -v SOURCE_JOB=311340.bcm11,SPHERE_JOB=311739.bcm11 rust/pbs/point_types.pbs
qsub rust/pbs/suite.pbs
qsub rust/pbs/secondary.pbs
qsub rust/pbs/package.pbs
qsub -v INCLUDE_MPI=1 rust/pbs/package.pbs
```

Keep HEAD at the selected revision until both package jobs start. Use the
full IDs from those commands in the same order below. Wait for all seven
jobs to finish before submitting the check. Use the complete point_types
matrix, including both guarded sphere and original serial cases.

```bash
qsub -v REVISION="$rev",RELEASE_JOB="$release",MPI_JOB="$mpi",BRIDGE_JOB="$bridge",SUITE_JOB="$suite",OTHER_JOB="$other",SERIAL_PACKAGE="$serial_pkg",MPI_PACKAGE="$mpi_pkg" rust/pbs/evidence.pbs
```

The checker re-extracts both packages and verifies checksums. It compares
the source trees, build files, test and example inputs, job scripts
(except log retention) and inventory rows against the selected revision.
Earlier jobs can supply the same sources even when their worktree revision
label predates the commit. Check the resulting job.log for exit=0 and
read validation.tsv and other.tsv. The two blocked entries must remain
visible. The checker expects the current 38-case bridge and inventory
totals. Review these gates when the tested model set changes. Passing this
check does not establish long-run parity or authorize deployment.

### Planar point selection and longer continuation

Use a completed serial package job and the serial C++ reference build.

```bash
qsub -v SERIAL_PACKAGE=313145.bcm11 rust/pbs/continuation.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/planar_history.pbs
```

The first example deliberately identifies the pre-fix archive. For a
candidate run substitute the new serial package ID. The four PBS workers
use seeds 1, 17, 123 and 4096 independently. For every primary input use
the archived solver and the original population sizes. Compare 200
updates against 97 plus 103, then load the endpoint again. Require
identical snapshots and final coordinates and check every copy count
after removing both extra rows at the unscheduled split. Job 313147
found one failure in 92 trials on revision `3f3c2eb`. The failure
happened before the split, on the original rev_2D model with seed 1.

The point scan at step 95 visits particles 584 and 1298 at separation
2.036363417588901 nm. Weight 1.8098821417473345 gives a threshold of
1.0196360698620903. The serial code compares its uniform draw with the
weighted threshold. A value above one ends the scan. The Rust live point
path now makes the same selection, leaving the stored history and
rigid assembly probability checks strict. An isolated unit test checks
both contracts. The release suite repeats the original 1,600-particle
case from a step 94 native checkpoint and checks the selected endpoints.

In 313149 the C++ control reached 200 and the old Rust build stopped
at 95. Job 313157 reused the completed C++ control with
`CPP_JOB=313149.bcm11` after checking the executable hash, inputs and
completion marker. The corrected build matched all 20 numbered GSL
states, printed XYZ and count rows through step 200, ignoring the extra
serial endpoint. The step 94 split also matched the uninterrupted
native snapshot and final random state. The schedule changes only
the stopping point and write intervals.

The committed fix is `24e472b`. Job 313160 passed 457 release tests
from the Git archive. Jobs 313161 and 313162 verified the serial and
Open MPI packages, respectively. Job 313165 reconciled those artifacts
with the MPI, bridge and two inventory checks in 313153 through 313156.
Using `SERIAL_PACKAGE=313161.bcm11`, job 313164 completed all 92 trials,
including the previously failing seed. These are finite restart checks.
The input schedules cover up to a billion iterations in production.

### Importing at the instant of capture

Run `qsub -v SOURCE_JOB=311340.bcm11,CAPTURE=1 rust/pbs/planar_history.pbs`.
This version saves a checkpoint every five steps. Load the C++ records
at 90, 95 and 100 with their own random states and run to 200. Require
the same terminal coordinates and stream. The separate two-site test
alters a bound checkpoint and a free checkpoint. It checks that only
a matching captured pair can have a negative residual and that the
reader rejects a wrong distance, sign, weight or residual.

At step 95, job 313163 recorded the old weight 1.80988695172285263268,
signed survival −0.01963897260110525345 and distance 2.03636341758890138109
for the bond between slots 584 and 1298. The previous reader loaded
step 90 and failed on the step 95 value. Job 313166 used the same
finished control with `CAPTURE=1,CPP_JOB=313163.bcm11`. All three
continuations matched through 200. These numbers are also in the
minimal test so it requires no cluster files.

For the extended candidate check add both `LONG_JOB` and `HISTORY_JOB`
to the variable list of [the evidence job](#checking-a-committed-candidate).
Use the continuation job from the candidate's serial package and the
planar comparison with `CAPTURE=1`. Supplying just one ID fails. The job
compares the seed and input lists and gathers all 92 terminal digests
in continuation.tsv alongside the two inventory reports.

### Native XYZ to PDB conversion

Run `cargo test -j1 --offline --locked --test data -- --test-threads=1`
for the small reader controls. A mixed body case has two templates,
different site counts and linked particles. Compare steps 0 and 10
byte-for-byte against the native PDB after blanking the component
column. Also test an empty frame, a subsequent populated frame, a
truncated body, an incorrect label, two types with the same prefix,
nonfinite numbers and field overflow. In `suite.pbs` extract step 10 for
each primary input and match the terminal XYZ atom count. Compare the
scheduled PDB when one was produced. The packaging job repeats the
comparison with its own extracted reader and rotating example.

### Full source and removal schedule

The `d89c575` solver passed 461 committed release checks (313187),
the package checks (313188, 313189), the 92 continuations (313190)
and the extended report (313191). The report includes 313183 through
313186 and 313180. All 23 extracted PDB frames had the expected atom
counts. The seven with contemporaneous native PDBs also matched every
byte except the component field.

```bash
qsub -v SERIAL_PACKAGE=313188.bcm11,SOURCE_JOB=311340.bcm11,GUARD_EMPTY=1 rust/pbs/population_long.pbs
```

Run the complete original create_destroy input from the packaged
revision. Seed 123 runs through 59,999 updates. A second worker
splits at 30,000. Job 313192 produced identical terminal native
checkpoints, coordinates and 30,001 joined count rows before the
reference comparison failed. On n065, the continuous run took 58.97 s
and 4,608 KiB peak RSS. The two segments took 28.47 and 30.61 s with
peak RSS at most 5,120 KiB. The final count was 6,130 plus one tracer.
The eight prespecified observations passed the Poisson checks from
[the plan](PLAN.md#complete-original-source-and-sink-schedule).
These timings describe one allocation and seed.

The baseline serial build fails the 500-update control at both
-O3 (312328 used in 313192) and -O0 (311340 used in 313193).
Its 67 observations through step 132 agree with Rust. Job 313197
rebuilt only main and the propagation function with debug symbols
in a private directory. At step 133, slot 341 is empty and has
myComIndex −1. The overlap pass at EXEs/nerdss.cpp line 1377 still
requests propagation. The group member list is empty at line 58 of
create_complex_propagation_vectors.cpp. The baseline terminates with
SIGSEGV. Rust compacts removed slots before further movement.

The explicit GUARD_EMPTY option inserts a skip for an empty slot only
in the private C++ overlap loop and saves guard.diff. In 313196, all
251 count observations through step 500 matched after this change.
For a repeat of the failure omit GUARD_EMPTY. To recheck the two
saved Rust results before running just the C++ control, supply
`POPULATION_JOB=313192.bcm11` with the same serial package. Use
`DIAGNOSE=2` with the -O0 reference job to reproduce the debugger
trace. Failure in the reference keeps the job unsuccessful.
The remaining 59,499 updates were checked by Rust continuation alone.

Job 313198 repeated the whole procedure from the package with
`GUARD_EMPTY=1`, including both full Rust runs, the time column and
the 500-update guarded C++ control. It exited successfully.

### Multiple independent planar types

The three additional point_types.pbs cases are flat-states, flat-free
and flat-reverse. The 12 points in three types have lateral diffusion
coefficients 5, 8 and 2. The first and last have two labels each. Test
with and without transitions and exchange the two labeled types in the
input. Job 313199 supplied the flat-states step 5 raw files under
`tests/fixtures/flat_many`. Job 313201 matched 35 complete controls,
350 imports and 105 pairs of C++ continuations. The Rust tests compare
step 5 through 10 snapshots with native continuation. They reject
changed populations even at constant total count, a group with the wrong
type's mobility and fixed links on independent points. The MPI job
compares rank output, motion modes and four-rank step 5 imports.

### Independent bulk and planar points

Use `qsub -v FLAT_ONLY=1,SOURCE_JOB=311340.bcm11,SPHERE_JOB=311739.bcm11 rust/pbs/point_types.pbs`
for the six independent plane cases. The three mixed models place a
free solution type between planar types, put the bulk type first, or
allow internal state changes on the bulk type. Job 313206 supplied
the step 5 text and GSL files for flat-mixed. The first case has nine
planar points and three bulk points. C++ writes zero for the global
plane flag and individual surface flags on particles and groups.
Validate each template count, group membership, composition,
mobility and redundant group center. Verify that only the planar points
stay at the bottom. Check that the unrelated template order and
state-changing types do not alter the random draw schedule relative
to C++. Each case has ten serial imports and three pairs of C++
reloads. The full job now covers 38 cases. The MPI job includes
the fresh and imported examples, local and resident motion, and
partitioned outputs.

### Resuming across Rust builds

Use two successful [continuation jobs](#planar-point-selection-and-longer-continuation)
with the same input snapshots, four seeds in the same order and matching
terminal digests. Supply the serial package used by the second job.
Keep the raw job directories until this check has completed.

```bash
qsub -v OLD_LONG=313190.bcm11,NEW_LONG=313216.bcm11,SERIAL_PACKAGE=313214.bcm11 rust/pbs/upgrade.pbs
```

Job 313219 resumed step 97 from d89c575 with the extracted 2c5403a binary
through step 200 for all 92 cases. The job first checks the job logs,
input manifests, binary checksums, revision IDs and input order. The
old and new step 97 files must match. The new binary opens the old
file and the resulting native checkpoint, final coordinates and count
table must match both builds' split runs byte for byte. The new terminal
digest must match the uninterrupted run. See the [saved digests](reports/2c5403a6df37/upgrades.tsv).

This checks upgrades that preserve the checkpoint encoding and dynamics
on the primary inventory. When a format or algorithm intentionally
changes, test its migration separately. New models have no prior output
in this comparison. The script fails if the two builds are identical,
a job is incomplete or any compared field changes.

### Structural surface dispatch

Run the five focused input tests offline from the checkout root.

```bash
cargo test --offline --locked -j1 --test coupled -- --test-threads=1 interleaved_sources population_rows_ extra_or_missing_products incomplete_plane
```

The two interleaving tests keep the order within each group and compare
the complete ten-step count table and terminal coordinates with the
original input. A native checkpoint loads with its own input and fails
with the other ordering because the file fingerprint changes. The
remaining tests delete and duplicate declarations. Incomplete population
or contact sets must fail in the relevant validator. Run the full
release, inventory, MPI and four-seed upgrade checks for changes to this
dispatch. The previous build for the upgrade is 2c5403a (313216).

### Multi-column reader regression

Run `cargo test --locked --offline -j1 --test data -- --test-threads=1`.
The eight-column test uses output captured from the original
`helper_scripts/pull_complex_allMABM_time.py` on a frame containing all
eight compositions with counts 11 through 18, followed by an empty
frame. The expected CSV uses the Rust time heading. See the
[example](DOWNSTREAM.md#extracting-multiple-series). The same commands
matched the historical script on the step 200 histograms from job
313480 (seed 123, primary cases 15, 17 and 18). Run the Python helper
in a private temporary directory because it writes a fixed file name.
Other tests cover multiple ranks, repeated timestamps, empty frames,
different type order, duplicate selections and invalid CSV labels.
The local package tests compare the selected count columns and
histogram entries of the extracted serial example.

### Full two-state schedule

```bash
qsub -v SERIAL_PACKAGE=313478.bcm11,SOURCE_JOB=312328.bcm11 rust/pbs/state_long.pbs
```

This job runs two serial Rust paths with seed 123 and an independent
optimized C++ prefix on three PBS cores. It uses the original
`unimolecular_reverse` input from the package's Git revision. The split
is at 10,000,000. Compare all count rows, the native terminal snapshot
and the final XYZ. Validate the sample times to six significant figures
and conserve 108 particles. The last update 19,999,999 is displayed as
2 seconds. The nine fixed observations use the [discrete two-state
law](#ensemble-calculations) and a tolerance of six standard deviations
plus one particle. Only the first 100,000 updates are compared to
unmodified C++, with a shorter nItr. The timing files are per process.
These checks do not estimate a distribution across independent seeds.

### Rebuilding MPI packages in independent directories

Pin both jobs to the same full commit with the command in the
[archive guide](README.md#local-release-archives). Each job makes
a new build workspace, uses the MPI lockfile and builds the serial
library and MPI wrapper under one Cargo workspace root. The packaged
`build-mpi.sh` contains the same steps for use in an allocation. It
copies the source tree and changes only the workspace membership
declarations in the copy. The normal checkout keeps its optional MPI
workspace separate. A package fails if any executable contains its
absolute PBS run directory.

The separate MPI workspace originally embedded absolute dependency
paths in diagnostic strings (313479, 313490). The first remapped builds
313493 and 313494 removed those paths, but their library hashes and Rust
symbol names still differed. The package comparison checks both archive
bytes and the results of resuming a two-rank planar simulation. It also
matches the named series selected from the rank histograms with the
global serial histogram and the summed rank count columns.

### Five-type serial restarts

The [CLI example](README.md#five-type-serial-restarts) and these quick
checks run from the repository root. The two `clat` copies in the
largest offline case need only the first two bins. The extractor
keeps four and checks that every omitted entry is empty or zero.
It keeps the remaining C++ text, GSL bytes and next XYZ rows.

```bash
cargo test --offline --locked -j1 --test coupled serial_cross -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
bash rust/reports/ccdd768ba5fc/verify.sh
```

The tests cover `leg1held`, `join12`, `cycle13` and `bridge_join`.
Compare the next lifetime and matrix rows after direct import,
native resume and serial re-import. Mutate the `tt` fallback, width,
matrix shape, impossible sizes, fractional durations, component clock,
product ID and shared counts. A separate 17-product dual-binder
model must fail export before creating an output directory.

For full coverage use PBS, a completed serial reference job and its
`cross.pbs` traces. Keep the original 500 bins. Replace job IDs below
with the corresponding successful jobs from the same core sources.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/cross.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,CROSS_JOB=312107.bcm11 rust/pbs/five_type.pbs
qsub -q kevlishvili -v REVISION=$(git rev-parse HEAD) rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -W depend=afterok:315283.bcm11:315284.bcm11:315279.bcm11 -v DIMERS_JOB=315279.bcm11,RAYON_JOB=315283.bcm11,HYBRID_JOB=315284.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,FIVE_JOB=315279.bcm11 rust/pbs/five_type_long.pbs
qsub -q kevlishvili -v FIVE_JOB=315279.bcm11,LONG_JOB=315294.bcm11 rust/pbs/five_type_resume.pbs
```

`five_type.pbs` runs seven single-thread cases concurrently. The
comparison checks each imported update through step 10, the three-way
stock reader at steps 1, 2 and 5, and every saved table. The parallel
job uses the matrix as `DIMERS_JOB`. The longer job runs six controls
to step 100, samples tables and RNG every ten steps, and checks native
recovery at step 50. After it succeeds, set `LONG_JOB` to its ID and
use the same `FIVE_JOB` for both long scripts. The archived pair used
315277 with the same solver sources as 315279. Check every frame of
each fresh run, then continue from steps 10, 50 and 90 by direct
import, native resume and serial re-import. The Python tests reject
unlisted rounding changes and corrupt duplicate frames.
See [the archive](reports/ccdd768ba5fc/README.md)
for measured differences. To check the local PBS results and regenerate
the small fixtures in a temporary directory run the archive verifier
with `--local`.

### Conditional adapter restarts

Use the [CLI example](README.md#conditional-adapter-restarts) for
a single update. The quick tests use the original C++ files from
312097 with NUL state markers and the full LP64 random state. They
rebuild the model from the existing adapter cases, restore each
checkpoint directly, via native resume and via serial re-export, then
compare the next XYZ rows and RNG bytes.

```bash
cargo test --locked --offline -j1 --test coupled serial_network -- --test-threads=1
bash rust/reports/09c49ae179c4/verify.sh
```

The eight adapter inputs to the restart test cover each arm, release,
a missing capture, a symmetric leg cycle and a distinct-site leg join.
Corrupt the occupancy, condition order, shared counts, product sampling
list or disabled width to check rejection. A separate model sets
the disabled width to 73 and checks for header-only transition output.
An oversized width must fail serial export before creating files.

For complete coverage, submit the original adapter control and the
matrix under PBS. Replace the job IDs below with completed jobs from
the same binary or source revision. The mode comparison takes the
import job in `DIMERS_JOB`. Keep both serial files from the same step.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/adapter.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,ADAPTER_JOB=312097.bcm11 rust/pbs/implicit_dimers.pbs
qsub -q kevlishvili -v REVISION=$(git rev-parse HEAD) rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -W depend=afterok:314942.bcm11:314943.bcm11:314939.bcm11 -v DIMERS_JOB=314939.bcm11,RAYON_JOB=314942.bcm11,HYBRID_JOB=314943.bcm11 rust/pbs/assembly_types_parallel.pbs
```

For the arm cases the suffix gives the seed. The `seedN` cases use
seed N. All remaining cases use 123. Compare all intermediate
frames and GSL states on the three Rust paths. Run the stock C++
reader at steps 1, 2 and 5 with each of the three input pairs.
See [the archive](reports/09c49ae179c4/README.md) for comparison
details. Use `verify.sh --local` to include retained PBS files.

### Indirect and axial restarts

Run these short checks from the repository root. The fixtures are
unedited serial text with NUL state names and matching LP64 GSL
files from PBS 312062 and 312072. The expected next frame contains
the coordinate rows from the original trajectory.

```bash
cargo test --offline --locked -j1 --test coupled serial_network -- --test-threads=1
python3 -B rust/pbs/test_compare_network_xyz.py
bash rust/reports/823eb50c694f/verify.sh
```

Test `carry` on both sides of capture, `chain` after loop closure,
`near` with encounter history and `shared` after both direct types
attach. Compare the next XYZ rows and 5,000 RNG bytes after import,
native resume and a serial round trip. Check invalid species and
occupancy, product counts, lists, carrier balance, diffusion, loop
counts and an impossible event size with the correct total.

For the full run use PBS. Substitute the actual job IDs and keep the
same core sources for every job. Reuse the serial reference binary
from 8159fc9. Wait for each input job to finish successfully before
submitting its consumers or use `afterok` as below.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/surface_network.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/axial_surface.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,NETWORK_JOB=312062.bcm11 rust/pbs/implicit_dimers.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,AXIAL_JOB=312072.bcm11 rust/pbs/implicit_dimers.pbs
qsub -q kevlishvili -v REVISION=$(git rev-parse HEAD) rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -W depend=afterok:314921.bcm11:314922.bcm11:314917.bcm11 -v DIMERS_JOB=314917.bcm11,RAYON_JOB=314921.bcm11,HYBRID_JOB=314922.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -W depend=afterok:314921.bcm11:314922.bcm11:314918.bcm11 -v DIMERS_JOB=314918.bcm11,RAYON_JOB=314921.bcm11,HYBRID_JOB=314922.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -v NETWORK_JOB=314917.bcm11,AXIAL_JOB=314918.bcm11 rust/pbs/network_frames.pbs
```

`DIMERS_JOB` points to the completed import matrix for either family.
The frame audit takes both import jobs as inputs and checks intermediate
XYZ frames and GSL files, including all three Rust resume paths. Its
`NETWORK_JOB` and `AXIAL_JOB` refer to the import matrices. For
`implicit_dimers.pbs` they refer to the original C++ traces.
Keep the family name in report keys since several case names repeat.
The [report](reports/823eb50c694f/README.md) gives the comparison
rules and raw rounding data. Use `verify.sh --local` when the original
PBS outputs are available.

### Implicit dimer restarts

Run the three offline checks from the repository root. They use unedited
stock C++ text (including NUL state names), LP64 GSL state and the next
printed frame for a rod and three rotating-body cases. The planar check also verifies a join just after two captures.
The corruption check
mutates individual fields and requires import to fail.

```bash
cargo test --offline --locked -j1 --test coupled serial_implicit_dimers -- --test-threads=1
bash rust/reports/4e1605fdfe04/verify.sh
```

For the full comparison, first generate the serial reference inputs
under PBS. Use a validated 8159fc9 binary with GSL. Substitute actual
job IDs throughout. Wait for `exit=0` in each prerequisite's `job.log`.
The planar reference can take many minutes to construct a radial table.
The same `PLANAR=1` run can supply both body job IDs on a fresh checkout.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/localization.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,TRACE_JOB=311633.bcm11 rust/pbs/local_capture.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,PLANAR=1 rust/pbs/surface_pair.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,RODS_JOB=311633.bcm11,CAPTURE_JOB=311635.bcm11,PLANAR_JOB=312048.bcm11,BODY_JOB=312044.bcm11 rust/pbs/implicit_dimers.pbs
qsub -q kevlishvili -v REVISION=$(git rev-parse HEAD) rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -W depend=afterok:314888.bcm11:314889.bcm11:314901.bcm11 -v DIMERS_JOB=314901.bcm11,RAYON_JOB=314888.bcm11,HYBRID_JOB=314889.bcm11 rust/pbs/assembly_types_parallel.pbs
```

Use the same core sources throughout. The mode comparison checks the
manifests and compares the source directories before launching.
Omitting `PLANAR_JOB` runs the 20 regular cases. Include it to test
a pair that reaches the plane on step 1 and joins on step 2.

1. Start each case with seed 123 and the original coordinates if supplied.
   Verify all ten GSL streams and the output tables against C++.
   Remove only the repeated terminal sample from the stock tables.
   For `two` only, fresh printed coordinates may differ by one unit
   in the sixth decimal place. Imported continuations require exact XYZ.
2. Import each step with its matching GSL file. Compare the final
   coordinates, GSL state, counts, pairs, observables and event blocks
   with uninterrupted C++. Check exact native restoration and compare
   the outputs after exporting and reimporting the same step.
3. Run the same C++ binary on original, converted and independently
   generated files. Compare trajectory, final frame, stream and four
   tables between all three runs. A model without labels can have a
   missing or empty observable file. Compare the stock restart stream
   with the uninterrupted stream separately. Use updates 1, 2 and 5
   normally, 5, 8 and 9 for `soluble` and 2, 5 and 8 for `planar`.
   The additional `soluble` replays from updates 1 and 2 shorten
   `numItr` identically in all three copies to end at update 8. Keep
   these separate from full-length comparisons. For `soluble`, the
   independent Rust start at update 2 has a known rounding difference
   at update 8. For `planar`, the independently generated checkpoint
   from update 2 changes the printed terminal x coordinate of a
   spectator site. In all three cases the script checks the exact row,
   component, six-place output and a maximum distance of 5e-9 nm per
   changed coordinate in the full-precision text file.
4. Import at step 1, write native and serial files at step 8 and resume
   to step 10 across serial, Rayon with one and four threads, four MPI
   ranks and two ranks with two threads each. Compare both output trees,
   the final snapshot against an unsplit run and the return from hybrid
   to serial. MPI and hybrid use `--local-contacts`.

For additional controls, run the slow C++ continuations separately
from the fast matrix. They start at `soluble` 1 and 2 and `planar` 1
with the original update limit, and allow up to 28 minutes per process
for the radial table. This job uses all nine allocated cores, each
running an independent reader. The order experiment takes its own set
of reference files. It exercises all four permutations of the two
rod site lists with three reaction scenarios apiece.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,DIMERS_JOB=314901.bcm11 rust/pbs/implicit_planar_restart.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11 rust/pbs/surface_order.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,ORDER_JOB=312003.bcm11 rust/pbs/implicit_dimers.pbs
qsub -q kevlishvili -W depend=afterok:314888.bcm11:314889.bcm11:314895.bcm11 -v DIMERS_JOB=314895.bcm11,RAYON_JOB=314888.bcm11,HYBRID_JOB=314889.bcm11 rust/pbs/assembly_types_parallel.pbs
```

The [archived results](reports/4e1605fdfe04/README.md) also include the
source hashes. Add `--local` to the verifier to check retained PBS jobs.

### Single-rule implicit surface restarts

The fixtures in `rust/tests/fixtures/serial_implicit` are unmodified
`RESTARTS/restart{1,2}.dat` and `RESTARTS/rng_state{1,2}` files from
the C++ reference jobs below. The text records contain NUL state names.
Keep both files binary-safe. The controls use seed 123, a capture at
update 1 and release at update 2.

| Prefix | Reference job | Directory | Model |
| --- | --- | --- | --- |
| box | 311620.bcm11 | cycle | Box with a two-site rod |
| sphere | 311622.bcm11 | cycle | Single offset site in a sphere |
| rod | 311667.bcm11 | large-cycle | Two-site rod in a sphere |

```bash
cargo test -j1 --offline --locked --test coupled -- --test-threads=1 implicit:: sphere_rod::spherical_carrier_checkpoint
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/implicit.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sphere.pbs
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sphere_rod.pbs
qsub -v SOURCE_JOB=311340.bcm11,ROD_JOB=311667.bcm11,BOX_JOB=311620.bcm11,SPHERE_JOB=311622.bcm11 rust/pbs/implicit_restart.pbs
qsub rust/pbs/mpi.pbs
```

Use successful replacement job IDs in the fourth submission. All
three generators must use the same reference executable. The script
checks its digest, snapshots the inputs and Rust source and validates
their hashes again after the run. From the 20 cases, resume each of
steps 1 through 10 in Rust. Require exact count suffixes, final XYZ
and GSL bytes from the uninterrupted C++ run. A C++ count table has
a duplicate final record. Reopen each resulting native checkpoint.
At steps 1, 2 and 5, compare three independent C++ continuations.

1. Use the original C++ file and its stream.
2. Import that pair into Rust and immediately export at the same step.
3. Export from a fresh Rust simulation at the same seed and step.

Require all three C++ continuations to produce the same trajectory,
final coordinates, count table and final GSL state. Also read the
second pair back into Rust and check the resumed Rust output.
Job 313505 passed 200 imports and 60 three-way comparisons. Job 313504
verified the box and rod imports with re-export under four replicated
MPI ranks and two ranks using `--local-motion`.

Check the separate `stock-rng-differences` file for divergence **within
the C++ executable**. In all 60 controls, the uninterrupted and resumed
C++ streams differ. For example, compare the carrier coordinates in
`source/box/free/RESTARTS/restart2.dat` and
`box/free/1-original/RESTARTS/restart2.dat` under job 313505. The
carrier moves again after restart. In box/cycle the two C++ runs even
differ in occupancy at step 7 after resuming step 1. Rust continues
the original stream without repeating that initial proposal.
For planar bound centers the importer checks the group pose first,
then corrects up to 1e-7 nm of vertical residual from serial bending.
The spherical carrier molecule is authoritative because the duplicate
complex record can still have the previous center.

### Full-duration surface validation

Use the unchanged `implicit_lipid` and `sphere` inputs from the selected
revision. Each job starts four single-threaded runs on four allocated
cores. Run the prefix comparison once the box job has finished.
Replace RUST_JOB with that job's ID and SOURCE_JOB with the C++ build.

```bash
rev=$(git rev-parse HEAD)
qsub -v REVISION="$rev",GEOMETRY=box rust/pbs/implicit_long.pbs
qsub -v REVISION="$rev",GEOMETRY=sphere rust/pbs/implicit_long.pbs
qsub -v SOURCE_JOB=311340.bcm11,RUST_JOB=313508.bcm11 rust/pbs/implicit_prefix.pbs
```

For seeds 123, 1 and 2 the uninterrupted runs end at 499,999 and
999,999 updates, respectively. Require 5,001 box and 10,001 sphere
samples per seed. Match free and bound counts against capacities 500
and 600 and populations 200 and 500. Check the independent site on
each box rod. Check the pair table against copy counts and require
nondecreasing cumulative capture and release totals. At every seed
recover from the 90% serial checkpoint, then compare all remaining
copy and pair rows and terminal coordinates and GSL bytes. Independently
split seed 123 at 50%, resume natively, join the two count files and
compare both terminal checkpoint formats, XYZ and GSL bytes.

The prefix comparison changes only the duration and output intervals.
For each geometry and seed, check 501 count rows, 11 trajectory frames,
the final coordinates and ten GSL files against 5,000 uninterrupted
C++ updates. Also import each of the 60 C++ checkpoints into Rust and
check every remaining frame, count and final GSL stream. The program
prints each nonzero XYZ discrepancy count and the first affected update.
Allow one unit of the printed XYZ precision (0.000001 nm) in a component.
Final coordinates for the six fresh runs must match byte for byte.

Job 313510 checked terminal outputs, counts and RNG. Inspection of
the intermediate XYZ files showed two one-unit discrepancies. Job
313511 added the frame comparisons and imports above. Only sphere
seed 2 showed differences in the fresh trajectories, at steps 4,000
and 4,500. At step 4,000, the serial records store -6.52755850158043
and -6.52755849928691 nm. They fall on opposite sides of a rounding
boundary. Counts, terminal files and GSL streams passed. No claim
of long-run distributional agreement follows from these three seeds.

The local distribution includes `example/implicit`. The package job
restarts at capture, reads back the exported release and compares the
terminal GSL stream and coordinates. MPI builds also compare the full
directory with a two-rank local motion replay.

### Two-site assembly restarts

```bash
cargo test -j1 --locked --offline --test coupled -- --test-threads=1 assembly::serial_two_site assembly::reject_damaged assembly::assembly_cancellation
qsub -v SOURCE_JOB=311340.bcm11 rust/pbs/sites.pbs
qsub -v SOURCE_JOB=311340.bcm11,SITES_JOB=311598.bcm11 rust/pbs/assembly_restart.pbs
qsub rust/pbs/mpi.pbs
```

Supply the completed serial build and matching sites job IDs. The
files under `tests/fixtures/serial_assembly` preserve the original C++
`RESTARTS/restart1.dat`, `rng_state1`, `restart2.dat` and `rng_state2`
from the two cycle directories of 311598. The first reactant is in
opposite slots in the two models. Preserve NUL state names and GSL
bytes. Test damaged pose and template data, survival, reciprocal bond
and group membership, free site lists and ordered product references.
Exercise distinct cancellation counts. The baseline stores the span
counter after displacement counters. Rust lists it before displacement.

Job 313516 verified 80 imports. Jobs 313517 and 313519 also checked
export. In each of the eight controls, import all ten steps. Compare
copy and pair rows through the endpoint, final XYZ, the final GSL
file and native checkpoint readback. Both 1,000-body populations are
included. Detect new captures by an old encounter on the current bond.
Validate pre-capture survival using free-body mobility. Keep other
surviving encounters using the current component mobility. A released
site comes last in its free list.

For steps 1, 2 and 5, load the original serial pair, an immediate Rust
re-export and the scheduled pair from a fresh Rust run into C++. All
24 three-way comparisons require identical resumed trajectories, copy
tables, final coordinates and GSL streams. Check Rust readback of the
conversion independently. Also repeat the single-rule surface tests
after any changes to the shared binary reaction layout.

The MPI test loads the bound hexamer example on four replicated ranks
and with two ranks using local contacts. Compare all generated files
against serial Rust. Packages include the same `example/assembly` pair
and test reloading the exported release at step 2. The MPI package
also runs the two-rank contact check after extraction.

#### Typed two-site restarts

Run the small tests first. Use PBS for the population runs. All scripts
below run from the repository root and keep output under
`target/pbs/<full job ID>/`. Replace retained IDs with completed jobs
from this checkout. Use `kevlishvili` for CPU slots where available.

```bash
cargo test --offline --locked -j1 --lib typed_join -- --test-threads=1
cargo test --offline --locked -j1 --lib only_a_current_split -- --test-threads=1
cargo test --offline --locked -j1 --test coupled assembly:: -- --test-threads=1
cargo test --offline --locked -j1 --test gsl -- --test-threads=1

source_job=311340.bcm11
qsub -q kevlishvili -v SOURCE_JOB="$source_job" rust/pbs/assembly_types_reference.pbs
types_job=314273.bcm11
qsub -q kevlishvili -v SOURCE_JOB="$source_job",TYPES_JOB="$types_job" rust/pbs/assembly_types.pbs
qsub -q kevlishvili -v SOURCE_JOB="$source_job",TYPES_JOB="$types_job" rust/pbs/assembly_types_long.pbs
qsub -q kevlishvili rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs
qsub -q kevlishvili -v TYPES_JOB="$types_job",RAYON_JOB=314332.bcm11,HYBRID_JOB=314333.bcm11 rust/pbs/assembly_types_parallel.pbs
```

The generator runs the stock C++ executable with seed 123. Six
three-particle controls omit transition logging in private template
copies. The 999- and 300-particle controls and the two additional A+C
and C+B release cases retain the original 20-bin tables. The latter
two use `intrinsic-cycle.inp` with the tracked `ac-start.txt` and
`cb-start.txt` coordinates. Copy the step 1 text and GSL file unchanged
to `{ac,cb}-1.{txt,bin}`. Take the nine XYZ rows after the iteration 2
header and `rng_state2` for the `-next` expectations. Preserve NUL
characters in the serial records.

For each step from 1 through 10, compare a direct Rust continuation to
the original final XYZ and GSL stream and the suffix of both count
tables. Compare all 189 lines per transition frame where enabled.
Require an identical native snapshot after a native stop and reload.
Read the converted text back into Rust. At steps 1, 2 and 5, resume
the stock executable from the original pair, a direct re-export and
a scheduled pair produced from a fresh Rust simulation. Compare the
three resulting trajectories, final XYZ, streams, count tables and
enabled transition outputs. The script excludes the extra terminal
frame of the original writer. The 300-particle control requires
`--serial-neighbors` for the C++ comparison.

For the parallel test, use two successful builds with matching core
sources. Import A+C and C+B at capture and the 300-particle case at
step 6. Compare all files through step 8, then resume each preceding
mode's native file through step 10. The sequence is serial, Rayon with
one worker, Rayon with four, four MPI ranks, two ranks with two workers
each and back to serial. MPI uses `--local-contacts`. Check the full
run against the original C++ endpoint as well as each native split.

The longer diagnostic runs each population at seeds 1, 17 and 123
for 1,000 steps. It requires byte-identical Rust continuations from
step 500. In `results.tsv` the first five flags compare fresh runs at
100-step intervals. The final flag checks the imported step independently
against its own C++ XYZ, GSL file and transition table. A successful
exit requires all 60 imports. Inspect the separate match flags for
trajectory agreement. For intrinsic seed 1 also check the step 500
release by comparing native and converted restarts through step 501.

To inspect individual differences, use a successful `assembly_types.pbs`
build. Job 314275 predates the joint wall reflection. It reproduces
the original step 60 failure. For the later solver set `BUILD_JOB` to
314299 to isolate the pre-release behavior. Set it to 314330 to
check the final fix. The diagnostic prints the first differing counter
or position above 2e-6 nm and keeps the two original XYZ files. The
1,000-step mode also requires identical final GSL bytes. Its `frames.tsv`
records the number of XYZ rows that differ in their printed digits and
the largest Euclidean difference in nm.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,TYPES_JOB=314273.bcm11,BUILD_JOB=314275.bcm11 rust/pbs/assembly_types_wall.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,TYPES_JOB=314273.bcm11,BUILD_JOB=314299.bcm11,SEED=17,END_STEP=400 rust/pbs/assembly_types_wall.pbs
```

To check all six trajectories at every step, submit these jobs.
The conflict diagnostic adds tracing to a private copy of the source.
It leaves the working tree unchanged.

```bash
for label in intrinsic macro
do
    for seed in 1 17 123
    do
        qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,TYPES_JOB=314273.bcm11,BUILD_JOB=314330.bcm11,LABEL="$label",SEED="$seed",END_STEP=1000 rust/pbs/assembly_types_wall.pbs
    done
done
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,TYPES_JOB=314273.bcm11 rust/pbs/assembly_types_conflicts.pbs
```

See the [recorded results](reports/9b2425ae5ec2/README.md) for
the model-specific limits and comparison tables.

#### Conditional two-site restarts

The conditional extension adds six `conditional-*` inputs with
transition logging. Use reference directory 314431 for this sixteen-case
baseline. The current generator also includes the four competing partner
cases below. The comparison scripts accept all three reference sets.
Run these small regressions locally.

```bash
cargo test --locked --offline -j1 --test coupled assembly::conditional_restart -- --test-threads=1
bash rust/reports/43bc84b50f71/verify.sh
```

For the step 1 fixture, keep the stock text file byte-for-byte,
including NULs. Copy `conditional-join/RESTARTS/restart1.dat` and
`rng_state1` to `rust/tests/fixtures/serial_assembly/conditional-1.{txt,bin}`
in that order. Use lines 25–33 of `conditional-join/DATA/trajectory.xyz`
and `RESTARTS/rng_state2` from the same case for `conditional-next.{txt,bin}`.
The regression compares the next frame and stream from fresh coordinates,
stock import, native reload and export followed by import. It also
corrupts both directions of rate and site records to test rejection.

Submit the following from the repository root. Substitute successful
job IDs as each dependency finishes. Build the reference with the
original executable. Use identical solver sources for all Rust modes.

```bash
source_job=311340.bcm11
qsub -q kevlishvili -v SOURCE_JOB="$source_job" rust/pbs/assembly_types_reference.pbs
qsub -q kevlishvili rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs

types_job=314431.bcm11
inputs=SOURCE_JOB="$source_job",TYPES_JOB="$types_job"
qsub -q kevlishvili -v "$inputs" rust/pbs/assembly_types.pbs
qsub -q kevlishvili -v "$inputs" rust/pbs/assembly_types_long.pbs
qsub -q kevlishvili -v TYPES_JOB="$types_job",RAYON_JOB=314436.bcm11,HYBRID_JOB=314437.bcm11 rust/pbs/assembly_types_parallel.pbs

build_job=314432.bcm11
for seed in 1 17 123; do
    qsub -q kevlishvili -v "$inputs",BUILD_JOB="$build_job",LABEL=conditional,SEED="$seed",END_STEP=1000 rust/pbs/assembly_types_wall.pbs
done
```

Check all columns of `results.tsv` in the long run. Its exit status
requires successful imports but allows trajectory differences to be
recorded. The per-step jobs compare both count files and check each
XYZ row within 2e-6 nm, then compare the final random streams.
Use [the report](reports/43bc84b50f71/README.md) to compare totals
and to verify the retained jobs with `--local`.

#### Competing two-site partners

`shared-cycle.inp` declares C(c1)+A(a1) first and A(a1)+B(b2)
second. The A(a1) template stores partner species 3 and 4 in numeric
order and reaction IDs 0 and 1 in declaration order. Product 0 binds
species 4. Swapping either array or changing the product on just one
end must fail validation. The occupied species, reciprocal site
records and per-product binding list must agree.

Run the following checks from the repository root.

```bash
cargo test --locked --offline -j1 --lib competing_ -- --test-threads=1
cargo test --locked --offline -j1 --test coupled -- assembly::shared_site_rejects assembly::serial_distinct_products --test-threads=1
bash rust/reports/724e084b52be/verify.sh
```

Use `hetTrimer` templates with transition logging and seed 123.
For `shared-ab`, `shared-ac` and `shared-both` the starting files
in `rust/tests/fixtures/trimers` are `intrinsic-cycle.txt`,
`shared-ac.txt` and `shared-both.txt` respectively. The last case
places both potential partners within encounter range of A. Rebuild
the `shared-ab` and `shared-both` fixtures in `serial_assembly`
using the same step 1 text and GSL files, step 2 GSL file and nine
XYZ rows as in the conditional procedure, from their own case folders.
The population case uses its own input and random initial coordinates.

Use PBS for the reference, comparison and mode builds. In the
following commands use the new full job IDs once each dependency
has finished successfully. The recorded IDs are for the
[archived comparison](reports/724e084b52be/README.md).

```bash
source_job=311340.bcm11
qsub -q kevlishvili -v SOURCE_JOB="$source_job" rust/pbs/assembly_types_reference.pbs
qsub -q kevlishvili rust/pbs/rayon.pbs
qsub -q kevlishvili rust/pbs/hybrid.pbs

types_job=314811.bcm11
inputs=SOURCE_JOB="$source_job",TYPES_JOB="$types_job"
qsub -q kevlishvili -v "$inputs" rust/pbs/assembly_types.pbs
qsub -q kevlishvili -v "$inputs" rust/pbs/assembly_types_long.pbs
qsub -q kevlishvili -v TYPES_JOB="$types_job",RAYON_JOB=314846.bcm11,HYBRID_JOB=314847.bcm11 rust/pbs/assembly_types_parallel.pbs
qsub -q kevlishvili -v TYPES_JOB="$types_job",RAYON_JOB=314846.bcm11,HYBRID_JOB=314847.bcm11,LONG_JOB=314813.bcm11 rust/pbs/assembly_types_parallel.pbs

build_job=314842.bcm11
for seed in 1 17 123; do
    qsub -q kevlishvili -v "$inputs",BUILD_JOB="$build_job",LABEL=shared,SEED="$seed",END_STEP=1000 rust/pbs/assembly_types_wall.pbs
done
```

Check for 200 imports, 60 three-way C++ comparisons, 120 long-run
samples, 50 short mode comparisons and three dense frame tables.
Check the individual long-run flags even when the PBS log reports
success. For the additional ten mode comparisons, set `LONG_JOB` to
a successful `assembly_types_long.pbs` job with stock checkpoints.
The recorded replay uses the original C++ files from 314813, including
the cases where the earlier Rust solver diverged. For seed 17, import
at step 200, switch modes at 220 and stop at 300. For seed 123, use
400, 420 and 500. Compare coordinates, counts and the GSL state to
C++ at the end of each window. Compare all mode outputs to the serial
Rust directories and the final native state to uninterrupted Rust.
Use `bash rust/reports/724e084b52be/verify.sh --local` with the retained
jobs to check the archived builds and original fixtures too.

#### Chain growth and ring closure

Run from the repository root. Replace the build, sites, bound-volume
and history IDs with the corresponding completed PBS jobs.

```bash
cargo test -j1 --locked --offline --test coupled assembly::serial_ -- --test-threads=1
qsub -v SOURCE_JOB=311340.bcm11,VOLUME_JOB=311830.bcm11 rust/pbs/assembly_history.pbs
qsub -v SOURCE_JOB=311340.bcm11,HISTORY_JOB=313531.bcm11,SITES_JOB=311598.bcm11 rust/pbs/assembly_restart.pbs
qsub rust/pbs/mpi.pbs
```

Job 313531 runs 50 original serial controls for 50 updates each.
It uses seeds 1 through 24 and 123 for each bound-volume setting.
Six controls gained a second join. Each closed the ring one step later.

| excludeVolumeBound | Seed and second join step |
| --- | --- |
| false | 7 at 9, 22 at 4 |
| true | 7 at 7, 11 at 7, 17 at 32, 24 at 43 |

Supplying HISTORY_JOB adds the six growing chains and both seed 123
controls to the eight earlier cases. Import each of their 50 checkpoints
for 480 imports in total. Require 48 three-way C++ reload comparisons,
including the steps immediately before, during and after each second
join. The two seed 7 inputs have overlapping free sites. Check the
fresh-run rejection, then generate scheduled exports from C++ step 1.
For every other case check a fresh Rust run against the original final
XYZ and each scheduled RNG file.

The serial_assembly fixtures store unmodified text and GSL files from
the named runs in 313531. For seed 11, preserve a free site's encounter
when its other site binds. Check the initial survival probability using
monomer mobility and evaluate the next density ratio using dimer
mobility. The test resumes at step 3, checks the joins through step 8
and compares the final coordinates and RNG with the original step 50.
Also reject an invalid loop count, an inconsistent histogram, a join
requiring four bodies in a three-body system, duplicated members,
damaged bond references and a changed exclusion flag.

MPI compares the step 4 chain and step 3 encounter with serial Rust
through step 10 on four replicated ranks and two local-contact ranks.
After package extraction, run `example/chain`, read the ring exported at
step 5 and compare final coordinates and RNG. The MPI package repeats
the chain with two ranks and compares the full output directory.

#### Auditing the encounter-weight correction

The v5 format is unchanged. The previous Rust solver reset some weights
after another site on the same particle bound. The new solver carries
them across the mobility change. Run the strict upgrade test by default.
For the specific transition from `cb130a4ac782` to `b42a5d7a2e1c` use
the following archived job IDs or equivalent reruns of those revisions.

```bash
qsub -v OLD_LONG=313528.bcm11,NEW_LONG=313566.bcm11,SERIAL_PACKAGE=313560.bcm11,ENCOUNTER_REVIEW=1 rust/pbs/upgrade.pbs
qsub -v SOURCE_JOB=311340.bcm11,OLD_LONG=313528.bcm11,NEW_LONG=313566.bcm11 rust/pbs/encounter_reference.pbs
qsub -v LONG_JOB=313566.bcm11 rust/pbs/downstream.pbs
```

The review mode checks both full revision IDs. It compares all step
97 and step 200 states before attempting an upgrade. For the two trimer
models, `pbs/encounter_upgrade.py` enumerates the exact changed particle
and site pairs by seed and iteration. Only weights at those positions
and the corresponding file checksums can change. Reject changes elsewhere
and reject missing differences. Every upgraded file must match the fresh
new run byte for byte. Compare coordinates and copy tables with both
versions. The default upgrade test continues to require byte equality
with the older version too.

The original C++ executable provides an independent check of the new
weights using its per-molecule arrays, read by `pbs/encounter_reference.py`.
Use the supplied 1,000-particle populations and original rates, stop at
step 200 and save intermediate files every 97 updates. The downstream
check is described in [the data reader guide](DOWNSTREAM.md#verifying-the-data-reader-on-the-primary-inventory).

#### Original two-site populations through 1,000 steps

```bash
qsub -v SOURCE_JOB=311340.bcm11,SERIAL_PACKAGE=313560.bcm11 rust/pbs/assembly_prefix.pbs
```

Use a successful reference build and a serial package with the
two-site exporter. The job runs one worker per seed on PBS. It keeps
the original populations, rates, geometry and timestep, and modifies
the stop and output schedule in private copies. Each worker runs
`homoTrimer` and `hexamer` for seed 1, 17 or 123. It checks a native
split at step 500 against the full Rust run at 1,000. It also reads
ten numbered serial checkpoints from each writer.

The comparison records the largest component, the number of retained
Rust encounters, how many lack a corresponding C++ record, and how
many common records differ in weight by more than 1e-12. It compares
the GSL files, serial counters including all event bins and the XYZ
rows at the same steps. A successful job means the trajectories and
native replays completed. Inspect `results.tsv` for cross-language
differences. A gap in RNG or XYZ can invalidate a direct comparison
of later encounters even when the populations agree.

To find the first changed update and check the corrected implementation,
use successful jobs in place of the archived identifiers below. The
trace job samples every step unless STRIDE requests less frequent
restart files. Its original serial model and physics are unchanged.

```bash
qsub -v SOURCE_JOB=311340.bcm11,SERIAL_PACKAGE=313560.bcm11,PREFIX_JOB=313572.bcm11 rust/pbs/assembly_trace.pbs
qsub -v SOURCE_JOB=311340.bcm11,SERIAL_PACKAGE=313560.bcm11,PREFIX_JOB=313572.bcm11,MODEL=hexamer,SEED=17,END_STEP=100 rust/pbs/assembly_trace.pbs
qsub -v SOURCE_JOB=311340.bcm11,SERIAL_PACKAGE=313560.bcm11,PREFIX_JOB=313572.bcm11,SEED=123,END_STEP=800,STRIDE=10 rust/pbs/assembly_trace.pbs
qsub -v TRACE_JOB=313574.bcm11,PREFIX_JOB=313572.bcm11 rust/pbs/assembly_compare.pbs
qsub -v BUILD_JOB=313580.bcm11,SECOND_JOB=313577.bcm11 rust/pbs/assembly_window.pbs
```

The first trace locates a ring opening at step 295. The contact
between 279 and 429 is absent from the loop trials on the release
step. Test imports before, during and after release. At step 294 the
two bound partner lists on a molecule may differ in order from the
site records. Use the individual records to map the partners and
validate the complete partner list independently.

The second trace locates a difference in the initial hexamer placement.
Seed 17 puts the first site of particle 776 too close to the first
site of 374. The C++ generator tests same-named sites too. For the
corrected comparison use `--serial-neighbors` for all three hexamer
seeds. Use the default search for the trimers. Keep the same mode
across each native split.

The third trace provides a step 700 checkpoint. The window job reloads
it in both modes. A join at step 767 between particles 206 and 686
needs a common translation at the lower wall. Require the 101 frames,
100 subsequent event rows and ten scheduled RNG files to match per
mode. A separate unit test checks the six printed coordinates of the
two rods with a 1e-5 nm tolerance after rounding the input to six
decimals. For the 60 sampled frames require byte equality of the
XYZ rows and RNG and numeric agreement of the recorded weights within
1e-12. These short histories include complexes of at most three bodies.

To verify every available frame of the three shorter traces against
the packaged solver, run the following command with the completed IDs.

```bash
qsub -v SERIAL_PACKAGE=313584.bcm11,TRACE_JOB=313574.bcm11,HEX_JOB=313575.bcm11,SECOND_JOB=313577.bcm11 rust/pbs/assembly_frames.pbs
```

The job checks count and bound-pair tables, including one optional
duplicate final C++ observation, and all 480 scheduled RNG files. It
uses decimal arithmetic for any different printed coordinates and fails
if the absolute difference exceeds one unit of the last printed place.
The [saved report](reports/96f29ffdd333/README.md) records the one
observed difference. The 60 sampled full-run frames are checked
separately without this rounding allowance.

## Long follow-up and two-host validation

[Stage 9ax](reports/a8ac1ce55014/README.md) contains per-frame and
per-run evidence. From the repository root the following small checks use
only archived tables. Add `--local` to require the retained PBS outputs.

```bash
bash rust/reports/a8ac1ce55014/verify.sh
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -j1 -- -D warnings
```

Run the simulations, trace extraction and timing on PBS. The defaults
below use the original stock executable and object tree in `311340.bcm11`,
the paired runs in `315633.bcm11`, legacy inputs in `312172.bcm11` and
the plane model in `315620.bcm11`. Recreate those inputs with the
[previous recipes](#natural-collisions-and-tx1) if needed. Substitute the
corresponding job IDs via `SOURCE_JOB`, `PAIR_JOB`, `TRACE_JOB` and
`PLANE_JOB`. The plane controls retain the `315639.bcm11` serial executable
by default. Set `BUILD_JOB` to a successful hybrid build to check a newer
solver. Use a clean build of the C++ reader for TX1.

```bash
qsub -q kevlishvili rust/pbs/first_divergence.pbs
life=$(qsub -q kevlishvili -v END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
for script in rust/pbs/{anchor_window,trimer_scan}.pbs rust/reports/a8ac1ce55014/extract.pbs
do
    qsub -q kevlishvili -W depend=afterok:"$life" -v LIFE_JOB="$life" "$script"
done
qsub -q kevlishvili rust/pbs/tx1.pbs
plane=$(qsub -q kevlishvili -l walltime=01:00:00 rust/pbs/plane_long.pbs)
qsub -q kevlishvili -W depend=afterok:"$plane" -v PLANE_LONG_JOB="$plane" rust/pbs/plane_audit.pbs
hybrid=$(qsub -q kevlishvili -l walltime=00:20:00 rust/pbs/hybrid.pbs)
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid",BASE_JOB=315639.bcm11 rust/pbs/resident_nodes.pbs
```

The window checks expect the original seeds, model bytes and horizon.
Use `FIRST_SEED` and `END_STEP` for other cohorts, with a positive multiple
of 5,000 for the horizon. Each snapshot has a same-step `.ages` file
containing the seed, iteration, next ID and open body and site intervals.
The raw solver snapshot alone cannot recover the beginning of an interval.
The branch scan changes only the random stream for one update. Run the
`long_anchor_replays` unit test in the release validation job for seven
single-step witnesses without the diagnostic build.

The two-node job requests scatter placement and checks both host counts
and binding. It selects the peer route for Open MPI TCP. Check `job.log`
for `exit=0` and `results.tsv` for 27 measured runs. The comparison
includes startup, simulation, output and shutdown. The stock trajectory
comparison in `plane_long.pbs` and `plane_audit.pbs` records mismatches
even when both jobs succeed. Inspect the tables before claiming parity.

## Serial and distributed follow-up

Run `bash rust/reports/482cb62c75ac/verify.sh` from the root. Add
`--local` on the original filesystem to cross-check retained PBS files.
The release suite includes `paired_serial_cluster_prefixes`,
`long_anchor_replays` and `restore_after_opening_each_ring_edge`.
The report checker uses Python 3 and the standard library.

For fresh measurements, keep the working tree stable until all PBS jobs
have copied their inputs. These commands use the original controls in
`target/pbs`. Substitute jobs from the earlier reproduction sections if
the local scratch tree has expired. `PAIR_JOB` needs the eleven paired
cases, `LONG_JOB` the stock trajectory, restart pairs and C++ continuations,
and `SOURCE_JOB` the baseline C++ objects. The probe needs Git history.
`BASE_JOB` for the two-node run is a previous hybrid build. Use distinct
build IDs for the old and new executables.

```bash
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,LONG_JOB=315647.bcm11 rust/pbs/plane_probe.pbs
pairs=$(qsub -q kevlishvili -v PAIR_JOB=315633.bcm11,LONG_JOB=315647.bcm11 rust/pbs/serial_followup.pbs)
qsub -q kevlishvili -W depend=afterok:"$pairs" -v PLANE_LONG_JOB=315647.bcm11,REPLAY_JOB="$pairs" rust/pbs/plane_audit.pbs
qsub -q kevlishvili -v BASE_JOB=315512.bcm11 rust/pbs/natural.pbs
life=$(qsub -q kevlishvili -v FIRST_SEED=17,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
qsub -q kevlishvili -W depend=afterok:"$life" -v LIFE_JOB="$life" rust/reports/482cb62c75ac/extract.pbs
qsub -q kevlishvili -W depend=afterok:"$life" -v LIFE_JOB="$life",FOLLOWUP=1 rust/pbs/anchor_window.pbs
tx=$(qsub -q kevlishvili -v TRACE_JOB=312172.bcm11,PLANE_JOB=315620.bcm11 rust/pbs/tx1.pbs)
qsub -q kevlishvili -W depend=afterok:"$tx" -v CPP_JOB="$tx",BUILD_JOB="$tx",TRACE_JOB=312172.bcm11 rust/pbs/transmit.pbs
hybrid=$(qsub -q kevlishvili rust/pbs/hybrid.pbs)
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid",BASE_JOB=315667.bcm11,COPIES=262144,STEPS=96 rust/pbs/resident_nodes.pbs
```

For the historical trimer witnesses only, use
`-v BASELINE=1,COHORT=17,LIFE_JOB=315675.bcm11` with `anchor_window.pbs`.
That partial cohort used `5440703`. Retain its blocks for diagnosis only.
The updated kernel changes the trajectories before those blocks end.
Use `FOLLOWUP=1` on the corrected cohort to replay observed losses,
including both immediate snapshots and the complete 5,000-step block.
The current window tool expects a preceding checkpoint for every loss.
For an earlier loss, replay from the original initial state.
Read [9ay results](reports/482cb62c75ac/README.md) before interpreting
the output. A successful job alone does not establish C++ equivalence.

## Cluster guard and motion profile

Recompute the [9az report](reports/16a045d51067/README.md) with
`bash rust/reports/16a045d51067/verify.sh`. Add `--local` to check retained
scratch files. The full release job includes the historical C++ prefixes,
the corrected C++ digests, a long-lived particle, the fused-ring fixture,
terminal-state selection and the polar MT refill test.

From the repository root on the original system, use the following
jobs. Replace historical scratch IDs using the earlier recipes when
needed. The raw coordinate probe uses the original C++ objects and
writes diagnostic binary64 files on the compute node. Run
`plane_precision.py` from a separate output directory to analyze an
existing probe folder without repeating the simulation. The report
compares both versions on identical raw C++ output.

```bash
qsub -q kevlishvili -l walltime=00:25:00 -v REVISION=16a045d5106757bbdb7a29fbf0d92c34e6c13eda rust/pbs/validation.pbs
qsub -q kevlishvili -v LONG_JOB=315647.bcm11,SOURCE_JOB=311340.bcm11 rust/pbs/plane_precision.pbs
serial=$(qsub -q kevlishvili -v PAIR_JOB=315633.bcm11,LONG_JOB=315647.bcm11 rust/pbs/serial_followup.pbs)
qsub -q kevlishvili -W depend=afterok:"$serial" -v PLANE_LONG_JOB=315647.bcm11,REPLAY_JOB="$serial" rust/pbs/plane_audit.pbs
cpp=$(qsub -q kevlishvili rust/pbs/tx1.pbs)
qsub -q kevlishvili -W depend=afterok:"$cpp":"$serial" -v FULL_JOB="$cpp",RUST_JOB="$serial" rust/pbs/cluster_guard.pbs
qsub -q kevlishvili -W depend=afterok:"$cpp" -v CPP_JOB="$cpp" rust/pbs/placement.pbs
for script in rust/pbs/{transmit,transmit_multi}.pbs
do
    qsub -q kevlishvili -W depend=afterok:"$cpp" -v CPP_JOB="$cpp",BUILD_JOB="$cpp" "$script"
done
a=$(qsub -q kevlishvili -v FIRST_SEED=33,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
b=$(qsub -q kevlishvili -v FIRST_SEED=49,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
for id in "$a" "$b"
do
    qsub -q kevlishvili -W depend=afterok:"$id" -v LIFE_JOB="$id",FOLLOWUP=1 rust/pbs/anchor_window.pbs
done
qsub -q kevlishvili -W depend=afterok:"$a":"$b" -v FIRST_JOB="$a",SECOND_JOB="$b" rust/pbs/cohort.pbs
hybrid=$(qsub -q kevlishvili -l walltime=00:20:00 rust/pbs/hybrid.pbs)
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid" rust/pbs/resident_profile.pbs
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid",LAUNCH_ONLY=1 rust/pbs/resident_profile.pbs
```

The cohort extractor expects the two indicated 80,000-step batches.
Use the same geometry, seeds, release rates and time step to regenerate
the 9az statistics. Confirm each job's `exit=0`, check `guard.tsv`
against the corrected C++ binary and `replays.tsv` against historical
controls. Keep separate Open MPI rank files for profiling. See
[resident options](mpi/README.md#resident-motion-profiling).

## Natural topology and long parallel comparisons

[9ba evidence](reports/ea5cc6e5f4f2/README.md) can be checked with
`bash rust/reports/ea5cc6e5f4f2/verify.sh`. Add `--local` for retained
PBS files. The following jobs use the repository root, the original PBS
file naming scheme and the kevlishvili queue. For exact source recovery
use the solver commit named in the report. Use the existing job numbers
only where those input directories are still available.

### Geometry, topology and survival

```bash
qsub -q kevlishvili -v SOURCE_REV=ea5cc6e,FIRST_SEED=201,END_STEP=30000 rust/pbs/dense.pbs
qsub -q kevlishvili -v SOURCE_REV=ea5cc6e,FIRST_SEED=241,GROW_RINGS=1,END_STEP=22000 rust/pbs/dense.pbs
a=$(qsub -q kevlishvili -v FIRST_SEED=65,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
b=$(qsub -q kevlishvili -v FIRST_SEED=81,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
cohort=$(qsub -q kevlishvili -W depend=afterok:"$a":"$b" -v FIRST_JOB="$a",SECOND_JOB="$b" rust/pbs/cohort.pbs)
qsub -q kevlishvili -W depend=afterok:"$a" -v LIFE_JOB="$a",FOLLOWUP=1 rust/pbs/anchor_window.pbs
window=$(qsub -q kevlishvili -W depend=afterok:"$b" -v LIFE_JOB="$b",FOLLOWUP=1 rust/pbs/anchor_window.pbs)
qsub -q kevlishvili -W depend=afterok:"$window":"$cohort" -v WINDOW_JOB="$window",FIRST_JOB="$a",SECOND_JOB="$b",COHORT_JOB="$cohort" rust/pbs/witness.pbs
```

The cohort script accepts two contiguous 16-seed blocks. The witness
job targets the three particular steps observed at seeds 65–96. For
other batches, select the source by seed and check the number of
unique witnesses against the requested CPUs. Keep both sidecars per
5,000-step boundary. A cohort without a completed loss needs no loss
window. Never pool dense stress runs with the primary exposure.

The private diagnostic build records a bit field for each update.
Bit 0 indicates physical rollback, bits 1 and 2 indicate a retry by a
mobile trimer at widths 29 and 31, bit 3 indicates other trimer retries,
and bit 4 covers other retries. The bins also distinguish creation,
deletion, maximum independent cycle count before the step and loss of a
cycle edge with an alternative surviving path. Event rows preserve the
first case per combination. Only the PBS source copy contains counters.
The uninstrumented regression uses pre-update snapshots and checks both
the outcome and its continuation.

### Explicit-plane controls

```bash
raw=$(qsub -q kevlishvili -v LONG_JOB=315647.bcm11 rust/pbs/plane_extended.pbs)
corrected=$(qsub -q kevlishvili -v GUARD=1,LONG_JOB=315647.bcm11 rust/pbs/plane_extended.pbs)
qsub -q kevlishvili -W depend=afterok:"$raw":"$corrected" -v ORIGINAL_JOB="$raw",EXTENDED_JOB="$corrected",LATE_IMPORT=1 rust/pbs/plane_geometry.pbs
qsub -q kevlishvili -W depend=afterok:"$corrected" -v EXTENDED_JOB="$corrected" rust/pbs/plane_checkpoints.pbs
qsub -q kevlishvili -W depend=afterok:"$raw" -v LONG_JOB="$raw" rust/pbs/plane_fork.pbs
```

The stock driver uses 8159fc9. GUARD replaces associate_box.cpp and
determine_2D_bimolecular_reaction_probability.cpp. For the intermediate
pose-only control use GUARD=1,HISTORY=0 and omit LATE_IMPORT. That
historical input contains a negative weight at step 180. LATE_IMPORT=1
also compares a direct 180-to-200 restart to the longer Rust trajectory
and the final C++ RNG. The grid job checks all 27 intermediate imports
from 20 through 180. Inspect imports.tsv for individual failures.
Both builds add binary coordinate probes before printing. The probe
counts 46,400 rows per frame and requires a repeated last frame to be
identical. Each Rust import starts at 20. The first compared frame is
the imported state. The three-seed total is 543 frames and 27 later
RNG samples. To repeat only the Rust leg use RAW_JOB with the original
or corrected job number. The fork trace uses the selected C++ source for association and records
attempted joins, sweep draws and Rust post-sweep rejections. Use
`LONG_JOB="$corrected",CASES=989:160:185,TRACE_STEP=184` for the late
window. To reproduce the missing visit in 315999 use the pre-projection
Rust sources at `ea5cc6e` and the pose-only 315993 reference. Keep the
current trace script for that comparison.
Scratch from the historical failure contains complete stock data.
Recreating the original Rust failure requires the older solver.

### Parallel and archive tests

```bash
qsub -q kevlishvili -l walltime=00:25:00 -v REVISION=0b7e177bda64f4b0aea683e86cd902e5b446d3c5 rust/pbs/validation.pbs
qsub -q kevlishvili rust/pbs/serial_offline.pbs
qsub -q kevlishvili -l walltime=00:20:00 rust/pbs/mpi.pbs
qsub -q kevlishvili rust/pbs/rayon.pbs
hybrid=$(qsub -q kevlishvili rust/pbs/hybrid.pbs)
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid",LONG_PROFILE=1,STEPS=384 rust/pbs/resident_profile.pbs
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid" rust/pbs/decisions.pbs
qsub -q kevlishvili -W depend=afterok:"$hybrid" -v HYBRID_JOB="$hybrid" rust/pbs/archive_audit.pbs
```

The timing job compares all files and uses three repetitions per
configuration. The contact job requires six independent decisions on
the first update, retaining two competing pairs for the writer. The
[archive table](ARCHIVE_AUDIT_2026-12-19.md) records model rejection
separately from job failure. Check speedups on the target machine
before choosing an execution path.

### Repeated closures, growth and reactive MPI

See [stage 9bb](reports/9df5cf2ce0dd/README.md). From the repository
root, verify saved results with `bash rust/reports/9df5cf2ce0dd/verify.sh`.
Use `--local` to compare with the original PBS workspace as well.
For a fresh run, keep the source checkout unchanged until each job
has taken its snapshot. Submit builds and simulation work to PBS.

```bash
a=$(qsub -q kevlishvili -v FIRST_SEED=97,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
b=$(qsub -q kevlishvili -v FIRST_SEED=113,END_STEP=80000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
qsub -q kevlishvili -W depend=afterok:"$a":"$b" -v FIRST_JOB="$a",SECOND_JOB="$b" rust/pbs/cohort.pbs
qsub -q kevlishvili -W depend=afterok:"$a" -v LIFE_JOB="$a",FOLLOWUP=1 rust/pbs/anchor_window.pbs
dense=$(qsub -q kevlishvili -v SOURCE_REV=ea5cc6e,FIRST_SEED=241,GROW_RINGS=1,END_STEP=22000 rust/pbs/dense.pbs)
qsub -q kevlishvili -W depend=afterok:"$dense" -v DENSE_JOB="$dense" rust/pbs/reclose.pbs
qsub -q kevlishvili rust/pbs/serial_wide.pbs
qsub -q kevlishvili -l walltime=00:25:00 -v REVISION=9df5cf2ce0ddf8c6a74b06ed98d02db996f031ca rust/pbs/validation.pbs
qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/mpi.pbs
h=$(qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/hybrid.pbs)
for script in archive_audit decisions reactive_profile;do
    qsub -q kevlishvili -W depend=afterok:"$h" -v HYBRID_JOB="$h" "rust/pbs/$script.pbs"
done
qsub -q kevlishvili -W depend=afterok:"$h" -v HYBRID_JOB="$h",LONG_PROFILE=1,COPIES=65536,STEPS=128 rust/pbs/resident_profile.pbs
```

The follow-up script requires at least one completed whole-particle
lifetime. Seeds 113–128 have none. For new batches check the age rows
in observations.tsv first. The reclosure probe needs both saved
pre-opening frames. Each event row records seed, step, action, both
particle/site pairs and the cycle ranks of their component before and
after. Reclosure means that the same pair of sites formed a bond again.

The wide exchange test uses the 9ba inventory to define its 26 cases.
It adjusts C++ schedule fields only, and compares printed coordinates,
GSL state and the Rust readback of the C++ output. The standalone audit
uses default neighbor selection. The single-step model must reject
a request to continue past its end.

Reactive timing uses 2,000 particles in the unmodified reversible 3D
sample, 512 updates and three repetitions in rotated order. Each
parallel run uses two hosts. The script compares all files with a
serial oracle and records the final native digest and decision counts.
Resident timing uses an enlarged single-type switch model and checks
a rank-count change, two templates and an absorbing state separately.

## Extended follow-up and serial exchange

The [9bc report](reports/567d38852001/README.md) includes self-contained
checks of the saved results. From the repository root, run
`bash rust/reports/567d38852001/verify.sh`. Add `--local` on the original
cluster while the job directories remain available. The following commands
submit new jobs. Use a consistent checkout with the C++ changes through
`e70069b`. Scripts copy some working files at job start. Keep the checkout
unchanged until their snapshots are complete.

```bash
a=$(qsub -q kevlishvili -v FIRST_SEED=129,END_STEP=100000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
b=$(qsub -q kevlishvili -v FIRST_SEED=145,END_STEP=100000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
qsub -q kevlishvili -W depend=afterok:"$a":"$b" -v FIRST_JOB="$a",SECOND_JOB="$b" rust/pbs/extended_cohort.pbs
for j in "$a" "$b"; do
    qsub -q kevlishvili -W depend=afterok:"$j" -v LIFE_JOB="$j",FOLLOWUP=1 rust/pbs/anchor_window.pbs
done
c=$(qsub -q kevlishvili rust/pbs/remaining_reference.pbs)
x=$(qsub -q kevlishvili -W depend=afterok:"$c" -v REF_JOB="$c" rust/pbs/remaining_exchange.pbs)
t=$(qsub -q kevlishvili -W depend=afterok:"$x" -v REF_JOB="$c",EXCHANGE_JOB="$x" rust/pbs/turnover_exchange.pbs)
qsub -q kevlishvili -W depend=afterok:"$t" -v TURNOVER_JOB="$t" rust/pbs/turnover_followup.pbs
qsub -q kevlishvili rust/pbs/serial_wide.pbs
qsub -q kevlishvili -l walltime=00:25:00 -v REVISION=$(git rev-parse HEAD) rust/pbs/validation.pbs
qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/mpi.pbs
h=$(qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/hybrid.pbs)
for script in archive_audit decisions population_profile; do
    qsub -q kevlishvili -W depend=afterok:"$h" -v HYBRID_JOB="$h" "rust/pbs/$script.pbs"
done
for steps in 512 1024; do
    qsub -q kevlishvili -W depend=afterok:"$h" -v HYBRID_JOB="$h",STEPS="$steps" rust/pbs/batched_profile.pbs
done
```

## Late checkpoints and collective timing

Use the 9bd report in [reports/e2e89a33e784](reports/e2e89a33e784/README.md)
for saved evidence. Run the following from the repository root on the PBS
cluster. Use identical source for each cohort and for its dependent replays.
An execution combines the Git archive with selected working files, including
instrumentation from `late_exchange.py`. Keep the checkout stable until all
jobs have captured their sources.

```bash
a=$(qsub -q kevlishvili -l walltime=01:10:00 -v FIRST_SEED=161,END_STEP=150000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
b=$(qsub -q kevlishvili -l walltime=01:10:00 -v FIRST_SEED=177,END_STEP=150000,TRACE_GROUPS=1 rust/pbs/anchor_survival.pbs)
qsub -q kevlishvili -W depend=afterok:"$a":"$b" -v FIRST_JOB="$a",SECOND_JOB="$b",FIRST_SEED=161,END_STEP=150000 rust/pbs/extended_cohort.pbs
for job in "$a" "$b"; do
    qsub -q kevlishvili -l walltime=00:35:00 -W depend=afterok:"$job" -v LIFE_JOB="$job",FOLLOWUP=1 rust/pbs/anchor_window.pbs
done
qsub -q kevlishvili rust/pbs/late_exchange.pbs
qsub -q kevlishvili -l walltime=00:25:00 rust/pbs/validation.pbs
qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/mpi.pbs
h=$(qsub -q kevlishvili -v NERDSS_MPI_BLOCKS=1 rust/pbs/hybrid.pbs)
for script in decisions population_profile scaling_profile; do
    qsub -q kevlishvili -W depend=afterok:"$h" -v HYBRID_JOB="$h" "rust/pbs/$script.pbs"
done
```

Check each exit status in `target/pbs/JOBID/job.log`. Review errors by
direction in `late.tsv`. In the scaling and turnover jobs a run only
contributes a timing after the output directory matches the serial control.
The profile measures time spent inside collectives, including rank skew.
Summing times across ranks cannot estimate wall time.

## Axial pair controls

Run the C++ scalar probe and deterministic traces in an isolated PBS
directory. Replace JOBID below with the full identifier of the completed
reference job. The reduced table excludes four bytes of GSL struct padding.
The legacy ratios in `original.tsv` were generated before the correction
in `db508a1` and must stay separate from `kernel.tsv`.

```bash
qsub -q kevlishvili rust/pbs/fiber_reference.pbs
qsub -q kevlishvili rust/pbs/fiber.pbs
qsub -q kevlishvili -v EXCHANGE_MODE=fiber rust/pbs/late_exchange.pbs
cmp target/pbs/JOBID/kernel.tsv rust/tests/fixtures/fiber/kernel.tsv
python3 -B rust/pbs/fiber_controls.py target/pbs/JOBID | cmp - rust/tests/fixtures/fiber/trajectory.tsv
```

The five inputs cover intrinsic on-rates 1, 25 and 988.19, a non-default
capture area of 1.25 nm² and off-rates of 0, 10⁷ and 10⁸ s⁻¹. Seeds 1,
17, 123 and 832 start at contact. In each trajectory check the axial
position within 0.501 × 10⁻⁶ nm, fixed transverse axes, bond count, full
GSL state checksum and intermediate native restart. The 192 scalar controls
exercise positive-radius and zero-radius cases. The latter are kernel tests
only. Use the full release job above for non-fiber regressions.

For the multi-particle replay, pass the full ID of a completed
`fiber_reference.pbs` build from the same source. Set
`REBUILD_RELEASE=1` to rebuild both C++ release files from the working
tree. This leaves the prior build intact. The script reports the first
differing frame in each column of `many.tsv` and exits unsuccessfully
on any mismatch.

```bash
qsub -q kevlishvili -v REFERENCE_JOB=316146.bcm11,REBUILD_RELEASE=1 rust/pbs/fiber_many.pbs
qsub -q kevlishvili -v REFERENCE_JOB=316146.bcm11,REBUILD_RELEASE=1,MIXED=1 rust/pbs/fiber_many.pbs
```

For mixed and simultaneous-release archive checks, run
`qsub -q kevlishvili -v EXCHANGE_MODE=mixed rust/pbs/late_exchange.pbs`
and `qsub -q kevlishvili -v EXCHANGE_MODE=many rust/pbs/late_exchange.pbs`.
Use an instrumented binary from a prior job only when the C++ input
manifests and binary checksum match. Set `REFERENCE_JOB` to its full job
identifier. The default fresh build does not require a prior allocation.

To reproduce the 193–224 cohort, use the [late checkpoint commands](#late-checkpoints-and-collective-timing)
with seeds 193 and 209, `END_STEP=200000` for simulation and coverage,
`FIRST_SEED=193` for coverage and
`REVISION=37a2b3eaa68828fd5cb74728b5b86e93d20fddb2` on both simulation
and replay jobs. Allow 02:30:00 for simulation and 01:20:00 for replay.
The pinned replay checks the simulation revision before compilation.

## Legacy MPI neighbor messages

Run `cargo test -j1 --locked --offline --test data mpi_wire` from the root
for the [four captured sends](tests/fixtures/mpi_wire/README.md) and
synthetic site-order, lipid, external and connectivity cases.
The [CLI examples](mpi/README.md#legacy-neighbor-messages) run without MPI.

With the original PBS output available, the following command verifies
the 320 unimolecular sends from two and four ranks. The expected totals
are 6,587,376 bytes and 16,752 molecules, each in a singleton complex.

```bash
set -o pipefail
cargo build -j1 --locked --offline --bin nerdss-data
target/debug/nerdss-data mpi-wire --topology target/pbs/316182.bcm11/rank{2,4}/wire-*.bin |
    awk -F '\t' 'NR>1 {n++; b+=$1; m+=$2; if (NF!=10 || $2!=$3 || $2!=$4 || $2!=$5 || $6 || $7 || $8 || $9) exit 1}
                 END {print n,b,m; if (n!=320 || b!=6587376 || m!=16752) exit 1}'
```

## Mixed fiber competition and neighbor replay

Check both queues before each submission. Choose the available queue
with the most free CPU slots that can accommodate the request. Use the
assigned CPU count per node and the backlog when comparing queues.
Substitute the selected queue for `QUEUE` below. No queue has priority.

```bash
qstat -Q maggard kevlishvili
pbsnodes -av -F json
qsub -q "$QUEUE" -v REFERENCE_JOB=316146.bcm11,REBUILD_RELEASE=1,MIXED=many rust/pbs/fiber_many.pbs
qsub -q "$QUEUE" -v COMPARE_JOB=316454.bcm11 rust/pbs/fiber_mixed_check.pbs
qsub -q "$QUEUE" -v REFERENCE_JOB=316181.bcm11,EXCHANGE_MODE=mixed-many rust/pbs/late_exchange.pbs
qsub -q "$QUEUE" -v CAPTURE_JOB=316182.bcm11 rust/pbs/mpi_wire_replay.pbs
qsub -q "$QUEUE" -v REVISION=dbaf1815b0f30a7d26358c3b18a342554f23b553 rust/pbs/fiber_modes.pbs
```

The job IDs refer to retained controls. For a new comparison set
`COMPARE_JOB` to the completed mixed-many run with 120 rows and no
failed or timed-out simulations. The strict comparison returns 1 on
any difference. The geometry job separately requires every first
divergence to coincide with a free-pair overlap in the C++ checkpoint.
See the [report](reports/dbaf1815b0f3/README.md) for the remaining differences.

## Competing 1D and 3D reactions

Select the less busy eligible queue before each job as above.
Run `qsub -q "$QUEUE" -v REFERENCE_JOB=316146.bcm11,REBUILD_RELEASE=1,MIXED=compete rust/pbs/fiber_many.pbs`
for the six permutations and
`qsub -q "$QUEUE" -v REFERENCE_JOB=316181.bcm11,EXCHANGE_MODE=compete rust/pbs/late_exchange.pbs`
for the restart controls. The [report](reports/9bi/README.md) covers the
one-site restriction, rates and observed product changes. To repeat the
short serial control use `cargo test -j1 --locked --offline --test fiber fiber_competes`.

## Ordered restart changes

Run the short checks with
`cargo test --locked --offline -j1 --test rate_restart --test schedule -- --test-threads=1`.
For #83 the axial history at step 2 must have weight 0.8136811778352725
within 1e-12, including a v13 write before advancing. Compare successive
partial changes to a combined file using the serial reaction table, RNG
and event counters. Schedules may bracket one surface extension.

Inspect both queues before each submission. Use the less busy eligible
queue and the same full revision for both jobs.

```bash
rev=a470cf66014e8fa14304a43c15ed3e4d85b96953
qstat -Q maggard kevlishvili
pbsnodes -av -F json
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/fiber_modes.pbs
```

The first job runs release integration tests including the longer fixtures
and documentation tests. The second compares split output, checkpoints
and returns to serial for both choices of promoter. Check the final
`exit=0` in each job log and count the data rows of `results.tsv`.

## Parallel promoter lines

Check both queues and use the less busy eligible one at each submission.
From the repository root at `c445ee4` use the retained reference jobs below.

```bash
cargo test --offline --locked -j1 --test fiber -- --test-threads=1
qsub -q "$QUEUE" -v REFERENCE_JOB=316146.bcm11,REBUILD_RELEASE=1,MIXED=parallel rust/pbs/fiber_many.pbs
qsub -q "$QUEUE" -v REFERENCE_JOB=316181.bcm11,EXCHANGE_MODE=parallel rust/pbs/late_exchange.pbs
python3 -B rust/reports/9bk/check.py
```

The [report](reports/9bk/README.md) retains both runs before and after #84.
The comparison script checks the saved tables. For new jobs inspect
`many.tsv` and `late.tsv` in the two respective PBS output directories.

## Conditional site switches

Use `cargo test --locked --offline -j1 --test site_switch -- --test-threads=1`
for the small cases. Choose the less busy eligible queue before each job.
The comparison uses the archived C++ executable from 316466, verified
against its recorded digest. The same revision applies to all three runs.

```bash
rev=aad3dc8
rev=$(git rev-parse "$rev")
qsub -q "$QUEUE" -v REVISION="$rev",REFERENCE_JOB=316466.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/fiber_modes.pbs
python3 -B rust/reports/9bl/check.py
```

Check `site.tsv` for 40 complete rows. Each of the three continuation
columns must be 1. See the [coverage notes](reports/9bl/README.md).

## Explicit and spherical cluster sweeps

Run the two small split checks with
`cargo test --locked --offline -j1 --test coupled cluster_exchange_and_splits -- --test-threads=1`.
Choose the less busy eligible queue separately for each submission.

```bash
rev=ba2cf6ecf64edf8b3731c6ccbac039795f7a7c4c
qsub -q "$QUEUE" -v REVISION="$rev",REFERENCE_JOB=316466.bcm11 rust/pbs/explicit_cluster.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/functional.pbs
python3 -B rust/reports/9bm/check.py
```

See the [report](reports/9bm/README.md) for the scope of the 51 reference
trajectories and the separate 31-contact substep test.

## Exterior compartment assembly

For the small models run
`cargo test --offline --locked -j1 --test coupled compartment:: -- --test-threads=1`.
The full population test and two deterministic substep and reflection
tests run in the functional job. Choose the less busy eligible queue
before each submission.

```bash
rev=0dfd1045f042c0c2a593d5da59fd60315b8cc5b3
qsub -q "$QUEUE" -v REVISION="$rev",REFERENCE_JOB=316466.bcm11,SUITE=compartment rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/functional.pbs
python3 -B rust/reports/9bn/check.py
```

See the [report](reports/9bn/README.md) for the initial coordinates,
two product layouts and limitations of the 16 comparisons.

## Competing point candidates on MPI

Use the less busy eligible queue before each submission. Keep the full
source revision fixed for these three jobs.

```bash
rev=ff4c836354e9c79e4dc2f4d414a161303995b8ce
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/candidates.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/fiber_modes.pbs
python3 -B rust/reports/9bo/check.py
```

Compare the full output trees and require two candidates for the initial
three-type competition and four for the axial chain. The [report](reports/9bo/README.md)
distinguishes the rate-change suffix from an unmodified continuation.

### Live migration of legacy records

Submit `rust/pbs/wire_migration.pbs` with a full `REVISION` on whichever of maggard and kevlishvili currently has more usable slots. The 2/3/4-rank runs compare complete records with an independent geometric reference on every rank and emit `migration.tsv`. Run `python3 -B rust/reports/9bp/check.py` to check the archived counts. The focused test `mpi_wire_routing_keeps_complete_groups_and_rejects_duplicate_producers` covers nonadjacent members and duplicate senders.

### Compartment transmission followed by binding

Use `SUITE=crossing` with `rust/pbs/site_switch.pbs`, a full `REVISION` and `REFERENCE_JOB=316466.bcm11`. See [9bq](reports/9bq/README.md). The script verifies event order in both directions, native restart identity and serial exchange. For #87 it checks the two radii sum to 800 nm at first divergence and every site shares the same translation. The report distinguishes exact coordinates from release differences at the last printed digit.

### Bulk point additions

Submit `rust/pbs/site_switch.pbs` with `SUITE=point_add`, `REFERENCE_JOB=316466.bcm11` and a full `REVISION`. The driver checks both orders of a rate change and a two-species addition. It compares an imported C++ parent, a native parent and split, and a return to C++. See [9br](reports/9br/README.md). Focused Rust tests in `tests/rate_restart.rs` also compare direct and staged changes from separate directories.

### Independent nearby fibers

Run `rust/pbs/site_switch.pbs` with `SUITE=independent`, `REFERENCE_JOB=316466.bcm11` and a full `REVISION`. Follow with `rust/pbs/fiber_modes.pbs` using `FIBER_LINES=1` and the same revision. The latter enables competing MPI candidates. The [9bs report](reports/9bs/README.md) defines the projected reference and the native checkpoint comparisons.

### Stateful two-site assembly exchange

Submit `rust/pbs/site_switch.pbs` twice at a full `REVISION`, with `SUITE=state_binding` and `SUITE=state_release`. Use `REFERENCE_JOB=316507.bcm11` for both. To rebuild the corrected reference, use `REBUILD_RELEASE=1,REFERENCE_JOB=316466.bcm11` on the release job, then use that new job as the reference. The [9bt report](reports/9bt/README.md) separates the original C++ comparisons from the corrected controls.

### Legacy reaction ownership

Run `rust/pbs/wire_migration.pbs` at a full `REVISION` to reproduce [9bu](reports/9bu/README.md). Compare `migration.tsv` with 9bp and `events.tsv` with 9bu. The focused `mpi_wire_reactions_consume_whole_inputs_once` test exercises conflicting claims and partial updates.

### Simultaneous compartment competition

Submit `rust/pbs/site_switch.pbs` with a full `REVISION`, `REFERENCE_JOB=316507.bcm11` and `SUITE=competition`. Compare the two three-body groups over ten steps and both serial restart directions. The [9bv report](reports/9bv/README.md) retains exact comparison flags separately from coordinate errors.

### Point additions with population changes

Submit `rust/pbs/site_switch.pbs` with `SUITE=dynamic_add`, `REFERENCE_JOB=316507.bcm11` and a full `REVISION`. Repeat with `SUITE=point_add` to cover the fixed population. The [9bw report](reports/9bw/README.md) describes both controls. Use the focused test `additions_between_births_preserve_live_ids_and_rate_history` in `tests/turnover.rs` for two additions separated by births and deaths.

### Dense explicit membrane clusters

Submit `rust/pbs/explicit_cluster.pbs` at a full `REVISION` with `REFERENCE_JOB=316507.bcm11,DENSE_PLANE=1`. The job records per-run maxima for contact count, substeps and retries in a private source copy. Omit `DENSE_PLANE` for the original 51 cases. The two `cluster_pair_fallback` unit tests also run in `rust/pbs/functional.pbs`. See [9bx](reports/9bx/README.md).

### Distributed point population updates

Submit `rust/pbs/candidates.pbs` with `POPULATION_EDITS=1` and the full `REVISION` for mode 3. The driver compares full output trees and asserts the owner, births and removals at every step, including resumed steps. Omit the flag to retest mode 2. See [9by](reports/9by/README.md).

## Soluble recapture across parallel tracks

Use `SUITE=transfer,REFERENCE_JOB=316507.bcm11` with a full `REVISION` on
`rust/pbs/site_switch.pbs`. Run `python3 -B rust/reports/9bz/check.py` for
the archive or supply a new transfer.tsv as its argument. The focused
integration test is `cargo test --offline --locked --test fiber released_bulk`.

## Stateful competition in boxes and spheres

Submit `rust/pbs/site_switch.pbs` at a full `REVISION` with
`SUITE=state_competition,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11`.
The sphere executable is the existing soluble sphere control. Run
`python3 -B rust/reports/9ca/check.py` for archived counts and eligibility.

## Two-site body additions

Submit `rust/pbs/site_switch.pbs` with `SUITE=body_add,REFERENCE_JOB=316507.bcm11`
and a full `REVISION`. The comparison includes the restart frame in the count
table. Run `python3 -B rust/reports/9cb/check.py` to verify the archive.

## Concurrent transmission and competition

Submit `rust/pbs/site_switch.pbs` at a pinned `REVISION` with
`SUITE=concurrent,REFERENCE_JOB=316507.bcm11`. Use `SUITE=crossing` and
`SUITE=competition` for the two earlier controls. Run
`python3 -B rust/reports/9cc/check.py` to verify the archived results.

## Ordered MPI contests and sphere additions

Use `CONTESTS=1` on `rust/pbs/candidates.pbs` with a pinned `REVISION`.
Run again with `POPULATION_EDITS=1,CONTESTS=1` for the birth and removal
controls. For sphere additions use `rust/pbs/site_switch.pbs` with
`SUITE=sphere_add,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11`.
Run `python3 -B rust/reports/9cd/check.py` for the archived tables.

## Natural explicit-membrane fallback

Use `CROWDED_PLANE=1,REFERENCE_JOB=316507.bcm11` with a pinned
`REVISION` in `rust/pbs/explicit_cluster.pbs`. The ordinary dense controls
use `DENSE_PLANE=1` separately. Run `cargo test -j1 --offline --locked
--test coupled crowded_plane` for the first frame. See [9ce](reports/9ce/README.md).

## Point labels, worker updates and directed MPI rounds

Use a full revision from `git rev-parse <commit>` for REVISION. Compare
both queues with `qstat -Q maggard kevlishvili` and `pbsnodes -av -F json`
before each submission. Set Q to the one with more free slots.

```bash
qsub -q "$Q" -v REVISION=$(git rev-parse 8dadbab),SUITE=point_observables,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
for flags in POPULATION_EDITS=1 CONTESTS=1 POPULATION_EDITS=1,CONTESTS=1; do
    qsub -q "$Q" -v REVISION=$(git rev-parse 621da3f),"$flags" rust/pbs/candidates.pbs
done
for job in neighbors serial_offline fiber_modes candidates functional; do
    qsub -q "$Q" -v REVISION=$(git rev-parse 7ed6381) "rust/pbs/$job.pbs"
done
for report in 9cf 9cg 9ch; do python3 -B "rust/reports/$report/check.py"; done
```

Compare results.tsv to 9bt and the default candidates.tsv to 9bo.
Use the [population packet sizes](reports/9cg/README.md) only for the
two runs with POPULATION_EDITS enabled.

## Cartesian ownership and contact snapshots

Run `cargo test -j1 --offline --locked --test space -- --test-threads=1`.
Use `qsub -q "$Q" -v REVISION=$(git rev-parse ec16ed5) rust/pbs/space.pbs`
and repeat for `rust/pbs/functional.pbs` after comparing the queues.
Compare space.tsv with [9ci](reports/9ci/space.tsv) and run
`python3 -B rust/reports/9ci/check.py`. Each MPI process checks exact
member records and identities against its own serial oracle before the
diagnostic table is collected.

## Distributed point dynamics

Run `cargo test --locked --offline -j1 --test space -- --test-threads=1`
and `qsub -q "$Q" -v REVISION=$(git rev-parse fb154b6) rust/pbs/domains.pbs`.
Use the same revision with space, functional, neighbors, candidates and
serial_offline PBS scripts. After the run, use `python3 -B rust/pbs/domains.py
target/pbs/316640.bcm11` on the raw output or `python3 -B
rust/reports/9cj/check.py` on the archived summary.

## Distributed shard continuation and balance

After selecting the queue, run `qsub -q "$Q" -v REVISION=$(git rev-parse
67feda8) rust/pbs/shards.pbs`. Repeat for domains and neighbors.
`python3 -B rust/reports/9ck/check.py` checks archived metrics. The raw
comparison uses `rust/pbs/shards.py` and the Rust merge command.

## Distributed ensemble and scaling

Read [the frozen protocol](reports/9cl/protocol.md) before running.
Use `qsub -q "$Q" -v REVISION=$(git rev-parse a3235bc) rust/pbs/domain_physics.pbs`
and repeat for domain_scale.pbs on two available nodes. Recheck available
slots before each job. See the [results](reports/9cl/README.md).

```bash
python3 -B rust/reports/9cl/check.py | cmp - rust/reports/9cl/intervals.tsv
python3 -B rust/reports/9cl/scaling.py | cmp - rust/reports/9cl/scaling.tsv
python3 -B rust/reports/9cl/regression.py target/pbs
```

The final command uses retained job directories. The first two require
only the repository. Additional release runs should record new job IDs.

## Changing rate conventions

Run `cargo test -j1 --locked --offline --test rate_restart
switch_between_macroscopic`. Submit `rust/pbs/site_switch.pbs` with
REVISION set to the full commit for 765c925, SUITE=macro_rates and
REFERENCE_JOB=316507.bcm11. Repeat for dynamic_add. Compare the former
to [9cm](reports/9cm/macro_rates.tsv) and the latter to 9bw.

## Stateful populations and mixed MPI

Choose Q afresh before each submission by comparing available cores and
queued jobs for maggard and kevlishvili. The second population run applies
#105 and #106 only in a private copy of the 316507 control.

```bash
rev=$(git rev-parse 6a78f46)
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_population rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_population,STATE_REFERENCE=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$(git rev-parse 04cb026) rust/pbs/legacy_peer.pbs
python3 -B rust/reports/9cn/check.py
python3 -B rust/reports/9co/check.py
```

Compare state_population.tsv from each job with the 9cn files
state_population.tsv and corrected.tsv respectively. Compare peer.tsv with
9co. The scripts check the archived results and require no cluster access.

## Two-site population exchange

Repeat both state_population jobs above at 8a03a61. Compare each fresh
trajectory table with 9cn and state_exchange.tsv with the respective
[9cp controls](reports/9cp/README.md). Run
`python3 -B rust/reports/9cp/check.py` and
`cargo test -j1 --locked --offline --test coupled dimer_release_orders`.

## Observing independent switches

Choose the queue with more available cores before each submission.

```bash
rev=$(git rev-parse 27813cc)
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=switch_observables rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/switch_modes.pbs
cargo test -j1 --offline --locked --test coupled shared_state_labels
python3 -B rust/reports/9cq/check.py
```

Compare both output tables to [9cq](reports/9cq/README.md). The last
command rechecks the archived results.

## Candidate 6fcf1ea

[The report](reports/9cr/README.md) links the [job list](reports/9cr/jobs.tsv).
Run these commands from the checkout root. The inventory check compares
the captured source manifests with the Git objects at the tested revision.

```bash
python3 -B rust/reports/9cr/check.py
python3 -B rust/reports/9cr/inventory.py
python3 -B rust/tools/feature_matrix.py --check
```

With the retained PBS directories, append `target/pbs` to the first two
commands to also check the logs, raw result tables and local packages.
For a new run set REVISION to the full commit ID and choose the queue
with more available slots before each submission. Reproduce the 9cl
workloads, 9cm macro_rates, 9cn state_population with both references,
9co legacy_peer, both 9cq jobs, thread_package and package with INCLUDE_MPI=1.
Submit rayon.pbs at that revision. Use the suite and secondary drivers on a checkout of that revision.
Compare the two inventory manifests before combining their evidence with
archived runs. Preserve old results and record fresh timing tables and job
IDs in a separate directory. The original clocks will not repeat.

## Candidate f39e5a9

Run from the checkout root. The first two commands recheck the
[archived evidence](reports/9ct/README.md). Run the last two commands
on the original filesystem to compare the retained PBS files as well.

```bash
python3 -B rust/reports/9cr/check.py --stage 9ct
python3 -B rust/reports/9cr/inventory.py --stage 9ct
python3 -B rust/tools/feature_matrix.py --check
cargo test -j1 --offline --locked --test serial free_gui_models -- --test-threads=1
python3 -B rust/reports/9cr/check.py --stage 9ct target/pbs
python3 -B rust/reports/9cr/inventory.py --stage 9ct target/pbs
```

Use `--stage 9cs` to reproduce the archived bfd3eab checks. Omitting
the stage selects 6fcf1ea. For new runs use the
[previous workload list](#candidate-6fcf1ea) with the new solver revision.
Check [job names](reports/9ct/jobs.tsv) and [supplemental jobs](reports/9ct/supplement.tsv).
Compare both queues and available CPU slots before each qsub and set Q
to the less loaded queue. Pin the input suites by checking their captured
manifests against the selected Git tree. Recalculate timings and package
digests for each new execution.

```bash
rev=$(git rev-parse f39e5a9)
driver=$(git rev-parse 4d65041)
qstat -Q maggard kevlishvili
pbsnodes -av -F json
qsub -q "$Q" -v REVISION="$rev" rust/pbs/physics_controls.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11 rust/pbs/mixed_placement.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",PACKAGE_JOB=316809.bcm11,REFERENCE_JOB=316507.bcm11 rust/pbs/consumers.pbs
```

The last job requires a completed INCLUDE_MPI=1 package from the same
solver commit, the serial reference, Xvfb, Tk, NumPy and GNU Octave.
Substitute fresh successful job IDs if rebuilding. The GUI exports are
run directly from a separate directory. Compare full and split native
states, exact repeated C++ output in the box, and all 375 rotated vectors.

## Candidate 5a6f546

The [9cu report](reports/9cu/README.md) records the PSF fix and the
same-version regression. Use the same workloads as
[9ct](#candidate-f39e5a9) with both REVISION and DRIVER set to the full
5a6f546 commit and PACKAGE_JOB set to 316854.bcm11.

```bash
cargo test --locked --offline -j1 --test serial cpp_ -- --test-threads=1
python3 -B rust/reports/9cr/check.py --stage 9cu target/pbs
python3 -B rust/reports/9cr/inventory.py --stage 9cu target/pbs
python3 -B rust/tools/feature_matrix.py --check
```

Omit target/pbs for the archived comparisons alone. To repeat the
200-step runs, select the queue with more available CPU slots before
each submission. Wait for the first job to finish successfully and
replace LONG_JOB with its ID. BEFORE_JOB must refer to the same set
of runs from the previous package with the two-row declaration.
Use the downstream driver at dc19810 or later.

```bash
qsub -q "$Q" -v SERIAL_PACKAGE=316854.bcm11 rust/pbs/continuation.pbs
qsub -q "$Q" -v LONG_JOB=316874.bcm11,BEFORE_JOB=316853.bcm11 rust/pbs/downstream.pbs
```

## Issue 101 review

For the final candidate use [P7–P11 on 7a1c86ea](reports/9aca/README.md) and the [Git-only checks](#frozen-7a1c86ea-candidate). The following is the earlier protocol and evidence.

Use the [P7–P11 work list](PLAN.md#issue-101-work-list) and the
[9cu job list](reports/9cu/jobs.tsv). These commands recheck the
archived stage controls and compare them to the retained PBS results
for `5a6f546`. Omit `target/pbs` on systems without the job directories.

```bash
for stage in 9ch 9ci 9cj 9ck; do
    python3 -B "rust/reports/$stage/check.py" || break
done
python3 -B rust/reports/9cr/check.py --stage 9cu target/pbs
python3 -B rust/reports/9cr/inventory.py --stage 9cu target/pbs
```

For P10 inspect the complete 32-step segment from job 316862.
The last two columns of each profile row are call count and elapsed
nanoseconds. The profile covers initialization and checkpoints as well as
ordinary steps. The [traffic table](reports/9cu/traffic.tsv) reports
application-level exchanges. Do not subtract these totals to infer wait time.

```bash
grep -h '^collective_profile ' target/pbs/316862.bcm11/full-logs/1/rank.*/stderr
```

For new runs [compare all five queues](#queue-selection), then follow
[P7](#point-labels-worker-updates-and-directed-mpi-rounds),
[P8](#cartesian-ownership-and-contact-snapshots),
[P9](#distributed-point-dynamics), [P10](#distributed-shard-continuation-and-balance)
and [P11](#distributed-ensemble-and-scaling) in order. Replace the historical
revisions in those sections with the same full solver commit. Preserve the
original results and record new timings, placements and deterministic
regressions together.

## Exchange timing controls

The [P10 comparison](reports/9cv/EXCHANGE.md) uses solver 13921dc.
The optional PBS directory enables an independent check of every step,
paired rank and merged file, and both sets of collective logs.

```bash
cargo test --locked --offline -j1 --test space exchange_profile_covers_only_solver_steps -- --test-threads=1
python3 -B rust/reports/9cv/exchange.py
python3 -B rust/reports/9cv/exchange.py target/pbs
```

To repeat the measurements, [choose Q](#queue-selection) separately for
each command. The jobs run both modes internally. Keep new measurement
tables separate from the archived times.

```bash
rev=$(git rev-parse 13921dc)
qsub -q "$Q" -v REVISION="$rev" rust/pbs/neighbors.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/shards.pbs
```

Require the same 42 neighbor records as 317017, and the same traffic
apart from durations as 317018. Verify all four continuations, the
migration boundary and the clustered load split. Inspect idle.tsv,
traffic.tsv, exchange.tsv and collectives.tsv. The solver uses the
[exchange timing option](mpi/README.md#exchange-timing) only for the
profiled variants. Run scaling without the option.

## Candidate 13921dc

The [9cv report](reports/9cv/README.md) combines P10 and P11 on one
solver revision. From the root, recheck all committed tables. Supply
`target/pbs` as shown to also check retained data, logs, placements
and archives. Omit it for the portable checks.

```bash
python3 -B rust/reports/9cr/check.py --stage 9cv target/pbs
python3 -B rust/reports/9cr/inventory.py --stage 9cv target/pbs
python3 -B rust/tools/feature_matrix.py --check
```

For a new set of runs, the [main](reports/9cv/jobs.tsv) and
[supplementary](reports/9cv/supplement.tsv) manifests include the
actual script and variable list for each job. Use
`qsub -q "$Q" -v "$variables" "$script"` after [checking the queues](#queue-selection).
Pin one full solver revision and the matching GUI driver. Run the
suite and secondary scripts from that checkout and check their source
manifests. The reference job was 316507.bcm11. STATE_REFERENCE=1
applies the two historical fixes only in a disposable reference copy.

Run package.pbs with INCLUDE_MPI=1 before consumers.pbs and
continuation.pbs. Set PACKAGE_JOB and SERIAL_PACKAGE respectively to its
full job ID. Set LONG_JOB for downstream.pbs to the successful continuation
job and keep BEFORE_JOB=316853.bcm11 for the historical PSF comparison.
Store new tables alongside the solver revision. The original [P11
protocol](reports/9cl/protocol.md) applies unchanged. Run the [P10
pair comparison](#exchange-timing-controls) separately from scaling.

### GUI reaction controls

Use the [9cw record](reports/9cw/README.md) for 50 Tk checks, 17 direct
and split trajectories, and 83 deterministic MPI segments. Verify the
archived tables alone or also read the PBS originals.

```bash
python3 -B rust/reports/9cw/check.py
python3 -B rust/reports/9cw/check.py target/pbs
```

For a rerun, check [queue availability](#queue-selection) before each
submission and set Q to an eligible queue. The first job uses a virtual
display, Tk and the reference executable from 316507.bcm11. Run the
second command after the first job ends with `exit=0`, using the returned
job identifier with its suffix for SOURCE_JOB. The newer MPI driver
fixes the directory collision while keeping the tested solver pinned.

```bash
rev=cf7da14c8eda80d88ddab3d74c0bd76261484077
driver=afbc27c34f904a8311b02c4658d95609c248be3c
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,MODE=check rust/pbs/gui_reactions.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB="$SOURCE_JOB" rust/pbs/gui_parallel.pbs
```

Run the ordinary controls with `REVISION="$rev"` on functional.pbs,
physics_controls.pbs and switch_modes.pbs. For the old input comparison
use solver and GUI_REVISION 13921dc, PACKAGE_JOB=317026.bcm11,
DRIVER=1e7096e and MODE=baseline. Expand both commits with
`git rev-parse` before submitting. MODE=probe records unimplemented
cases as well. Only MODE=check requires all serial comparisons to pass.

### Contact state controls

Use the [two-point comparison](reports/9cx/README.md) for directional
changes without a product bond. Select a queue with available slots.
The box reference is 316507 and the soluble-sphere control is 311745.
The job preserves the original output alongside the count-only,
direction and spherical-displacement controls. In check mode it requires
ten-step output equality with the final applicable control, plus a native
split at step four. Wait for a successful serial job before submitting
the parallel job with its full PBS ID in SOURCE_JOB.

```bash
rev=40a29b645f46f34ff28bdeda9ca5f2e74eb05be2
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,MODE=check rust/pbs/contact_states.pbs
qsub -q "$Q" -v REVISION="$rev",SOURCE_JOB="$SOURCE_JOB" rust/pbs/gui_parallel.pbs
python3 -B rust/reports/9cx/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9cw+9cx rust/pbs/archive_checks.pbs
```

The last job checks the archived tables against the original PBS paths.
Run the GUI, functional, physics and switch controls on the same revision
as the contact job. A full MPI run uses four ranks. The split changes
from four ranks to two two-thread ranks with local contacts.

### GUI serial exchange

The [9cy report](reports/9cy/README.md) uses the original GUI inputs
with per-step serial text and GSL checkpoints enabled. Select an available
queue for each command. Submit the second job only after the first has
finished successfully. Set SOURCE_JOB to the full new ID, including the
server suffix. The baseline 316507 directory supplies both the original
executable and objects for the serial peer.

```bash
rev=e72f9ea301c96ba6a15928efeff72496864d7260
driver=7b6875059434d44a680b4964c3bd2d299ba35007
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,MODE=check rust/pbs/gui_reactions.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB="$SOURCE_JOB",REFERENCE_JOB=316507.bcm11,EXTENDED=1,MODE=check rust/pbs/gui_exchange.pbs
python3 -B rust/reports/9cy/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9cy rust/pbs/archive_checks.pbs
```

The exchange job checks the direct run, imports from C++, immediate Rust
text round trips, continuations in C++ and the final readback. The driver
compares printed XYZ, final counts, the last transition table and RNG
bytes. It also checks every other field of the native snapshot separately
from coordinates, permitting the two documented legacy renumberings after
removal. The independent runs exercise all positive nonfinal split steps.
Use probe mode to archive differences. Only check mode enforces agreement.

### Legacy XYZ matrix

The [9cz report](reports/9cz/README.md) uses GUI, contact and serial
exchange runs listed there. The first command checks the committed
matrix. Set Q to an available queue before submitting either PBS check.
The archive check requires the original job directories.

```bash
python3 -B rust/reports/9cz/check.py
rev=96e9f283921364b99e9f644c4287fa4331c89db0
driver=31e5e6ba265d9e673b87e700d06fd677a52f5d9a
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",GUI_JOB=317144.bcm11,CONTACT_JOB=317103.bcm11,EXCHANGE_JOB=317146.bcm11 rust/pbs/legacy_xyz.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9cz rust/pbs/archive_checks.pbs
```

### Anchor replay and serial CI

Use an available queue for Q. The [9da report](reports/9da/README.md)
distinguishes cross-platform numerical agreement from the exact Kodiak
test. The replay job uses the solver that failed the old single-digest
check on Ubuntu. The renamed driver regenerates its 16 one-step outputs.
The final command reads the original job directories.

```bash
python3 -B rust/reports/9da/check.py
rev=3bda2f2ff1fd9819ce70e82c8d5e85193b81c6f9
driver=390a85805da31de68cc2cacf04dd95aabfc5186f
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/anchor_replay_reference.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)" rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9da rust/pbs/archive_checks.pbs
```

### Signed contact observations

The [matrix](reports/9db/README.md) uses the 317103 reference binaries
and inputs. Q is an available PBS queue. Use the original successful
317163 for the parallel replay, or replace its ID after a fresh serial
run completes. The final command compares the archived records on PBS.

```bash
python3 -B rust/reports/9db/check.py
rev=fc2723ea1b7c86478d9a9ebc4ccbf4afe1bec646
driver=6dcbcc83fd351c0eea8d78945e8242dbb1e09753
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",CONTACT_JOB=317103.bcm11 rust/pbs/contact_observables.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB=317163.bcm11 rust/pbs/gui_parallel.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9db rust/pbs/archive_checks.pbs
```

### Contact rate and template continuations

The [9dc matrix](reports/9dc/README.md) uses the unmodified C++ parents
and the labeled contact inputs from the indicated directories. Use Q for
an available PBS queue. Set SERIAL_JOB to a successful new serial job to
verify a rerun. The archive check reads the original directories.

```bash
python3 -B rust/reports/9dc/check.py
rev=ecf2d487e98bd29e95424485e39898579409cac0
driver=52e175cfb2b8c08c4b51851dd08116528859c6cc
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",EXCHANGE_JOB=317146.bcm11,CONTACT_JOB=317163.bcm11 rust/pbs/contact_edits.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SERIAL_JOB=317196.bcm11 rust/pbs/contact_edits.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dc rust/pbs/archive_checks.pbs
```

### Independent population observations

Run the [9dd](reports/9dd/README.md) table check anywhere. On Kodiak,
choose an available queue Q before each submission. The commands use the
original reference and serial directories. Substitute the successful
new job IDs in OBS_JOB and SOURCE_JOB to verify another build.

```bash
python3 -B rust/reports/9dd/check.py
rev=b9654216286b03f2bcf2b1997df757b8ecd0f73e
driver=ddd37e249fd403dc1ce61098399bd7112c92c659
qsub -q "$Q" -v REVISION=b597253835477dbf2af98d0ba67eb74d04640619,EXCHANGE_JOB=317146.bcm11 rust/pbs/population_label_reference.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",OBS_JOB=317199.bcm11 rust/pbs/population_observations.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB=317206.bcm11 rust/pbs/gui_parallel.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dd rust/pbs/archive_checks.pbs
```

### Dynamic population labels

The [9de report](reports/9de/README.md) compares the unmodified C++
executable with an independent build changing one initial count. Select
an available queue Q before each submission. To run a new chain, wait
for the first two jobs and use their IDs as OBS_JOB and ADJUSTED_JOB.
Use the successful serial Rust job as SOURCE_JOB. The archive checker
reads the original job directories.

```bash
python3 -B rust/reports/9de/check.py
rev=dc40815d1b60cffeeadacda87a55337be0fd3800
driver=7086f2783b07c105c1bc36a585b70d378ea03fae
qsub -q "$Q" -v REVISION=d51f0d87ff265ed29c521e6d8b3a93099f670d41,EXCHANGE_JOB=317146.bcm11 rust/pbs/dynamic_observation_reference.pbs
qsub -q "$Q" -v REVISION=598ea76dc7225a32ad75571e74074aab5596469f,EXCHANGE_JOB=317146.bcm11,FIX_PARENT=1,REFERENCE_JOB=316507.bcm11 rust/pbs/dynamic_observation_reference.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",OBS_JOB=317210.bcm11,ADJUSTED_JOB=317216.bcm11 rust/pbs/dynamic_observations.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB=317222.bcm11 rust/pbs/gui_parallel.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9de rust/pbs/archive_checks.pbs
```

### Coupled state labels

[9df](reports/9df/README.md) follows both directions of a point state
change. For new PBS runs select a free approved queue in Q before each
submission. Wait for the reference and replace OBS_JOB with its ID.
Wait for the serial job and use its ID as SOURCE_JOB. The last command
checks the archived evidence against the original directories.

```bash
python3 -B rust/reports/9df/check.py
rev=cdc782033446855fc053d66680093c46f82e1a32
driver=e3038009d19efba1b221f95fc0d4a1e58e5bc98a
qsub -q "$Q" -v REVISION=b0be73800eec4e13926ca4c2798f4703e8300421,EXCHANGE_JOB=317146.bcm11 rust/pbs/coupled_label_reference.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SUITE=coupled,OBS_JOB=317226.bcm11 rust/pbs/dynamic_observations.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB=317230.bcm11 rust/pbs/gui_parallel.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9df rust/pbs/archive_checks.pbs
```

### Mixed independent labels

[9dg](reports/9dg/README.md) compares a change to a second state with
creation, removal and parent channels. Keep the original executable
and the diagnostic copy with #105 and #106 separate. For a new run
wait for the two reference IDs, update OBS_JOB and ADJUSTED_JOB, then
pass the serial result as SOURCE_JOB. The archive check uses the
original PBS IDs.

```bash
python3 -B rust/reports/9dg/check.py
rev=1af6463b38e5254da6e6d7bf74c05ccf2e9c04ea
driver=6ddc417b5db6d607b7b2ff0bee6e4fdd58f29200
qsub -q "$Q" -v REVISION=8393559556b77bc787d6748380d44c06960a6fe5,EXCHANGE_JOB=317146.bcm11 rust/pbs/mixed_label_reference.pbs
qsub -q "$Q" -v REVISION=d01a7728d0500a290a5e2dd613370128477dd0ce,EXCHANGE_JOB=317146.bcm11,STATE_JOB=316705.bcm11 rust/pbs/mixed_label_reference.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",OBS_JOB=317233.bcm11,ADJUSTED_JOB=317234.bcm11 rust/pbs/mixed_observations.pbs
qsub -q "$Q" -l walltime=00:35:00 -v REVISION="$rev",DRIVER="$driver",SOURCE_JOB=317236.bcm11 rust/pbs/gui_parallel.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dg rust/pbs/archive_checks.pbs
```

### Mixed point exchange

Use both references from [mixed independent labels](#mixed-independent-labels).
The [9dh report](reports/9dh/README.md) distinguishes unmodified
imports, diagnostic imports, C++ self-restarts and both directions of
exchange. Select an available queue Q for each submission. The archive
check runs against the original jobs.

```bash
python3 -B rust/reports/9dh/check.py
rev=5895e8e032534d3d4277949e8ce52e82e3c778b4
driver=0f47ec9fabb2b0a6c084326c7a87adc006ea3ce7
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",EXCHANGE=1,OBS_JOB=317233.bcm11,ADJUSTED_JOB=317234.bcm11 rust/pbs/mixed_observations.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dh rust/pbs/archive_checks.pbs
```

### Terminal XYZ compaction

The [9di report](reports/9di/README.md) reruns the existing 358 trajectory
controls and adds the files from [mixed point exchange](#mixed-point-exchange).
For a new run use its successful result as MIXED_JOB. The two reference
jobs must supply the corresponding model directories.

```bash
python3 -B rust/reports/9di/check.py
rev=3f3ebadb23b6c202bcae728f9b3390f7b713ddc8
driver=56ef0898ec2adc8683b522d543b6ea3bc4af5a1a
qsub -q "$Q" -l walltime=00:35:00 -v REVISION="$rev",DRIVER="$driver",MIXED_JOB=317252.bcm11,ORIGINAL_JOB=317233.bcm11,ADJUSTED_JOB=317234.bcm11 rust/pbs/legacy_xyz.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9di rust/pbs/archive_checks.pbs
```

### Distributed pair competition

For [9dj](reports/9dj/README.md) use a currently available approved queue
Q. Run the table check locally or the full pinned raw check under PBS.
The multi-rule job includes all three order and eligibility variants,
the eight-point fixture and four continuation schedules.

```bash
python3 -B rust/reports/9dj/check.py
rev=f39b6366670d7920faa26f11d452d748bf3bca8b
driver=cbd3886192b318caea5566b65e1f9e7230e52788
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domains.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/domain_rules.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dj rust/pbs/archive_checks.pbs
```

### Distributed competition ensemble

[9dk](reports/9dk/README.md) uses a distinct frozen input. Preserve both
P11 gates when updating the solver. The second job retains the original
diffusion, kinetics and final-size criteria.

```bash
rev=140a92e9dfab37fcc771cc323ebacfb349e0ed1c
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_competition.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_physics.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dk rust/pbs/archive_checks.pbs
```

### Spatial owner output

[9dl](reports/9dl/README.md) checks files written by the actual owners.
Use the pinned revisions for the original control. Set both variables to
the new commit for a fresh candidate with its own test driver.

```bash
rev=84bbb84a25e3b42817bba4b5a74179d1b00beea3
driver=f9a80a23f6cb1c566ff76fe2868c077d2f722089
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/domain_output.pbs
python3 -B rust/reports/9dl/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dl rust/pbs/archive_checks.pbs
```

### Spatial bond events

[9dm](reports/9dm/README.md) checks #150, including the canceled release.
The driver processes each step even between table and CIF writes.

```bash
rev=4822f4e12b60b07aec744127a59152362669c8ab
driver=aff4e70ff457183735da6899d99595d14a35a081
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",EVENT_LOG=1 rust/pbs/domain_output.pbs
python3 -B rust/reports/9dm/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dm rust/pbs/archive_checks.pbs
```

### Spatial snapshots and streams

[9dn](reports/9dn/README.md) adds a restart at an archive-only step and
a zero-length segment. It checks the full JSON records, including empty
arrays, and compares the earlier changes and joins with 9dm.

```bash
rev=86b8c359243b8de1377a310457a8c4c940868958
qsub -q "$Q" -v REVISION="$rev",EVENT_LOG=1,SNAPSHOTS=1 rust/pbs/domain_output.pbs
python3 -B rust/reports/9dn/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dn rust/pbs/archive_checks.pbs
```

### Sparse owner changes

[9do](reports/9do/README.md) adds a second launch per layout to exercise
all entry points at a seven-step trajectory interval.

```bash
rev=1941a88753a5ab8b9dac36446c03e0412413906c
qsub -q "$Q" -v REVISION="$rev",EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1 rust/pbs/domain_output.pbs
python3 -B rust/reports/9do/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9do rust/pbs/archive_checks.pbs
```

### Independent owner states

[9dp](reports/9dp/README.md) covers mixed initial states, local
observations, motion and state distributions at fixed population.

```bash
rev=3a2d359bf14c6903e50c23c17f5e3eeee407c77e
driver=266f4095ea86384571cbcfa0e9319e18f7ab54af
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/domain_states.pbs
python3 -B rust/reports/9dp/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dp rust/pbs/archive_checks.pbs
```

### Owner pairs by state

Use [9dq](reports/9dq/README.md) to compare two templates to two states
of one template. The control must complete before the comparison. Check
the control log for exit=0 and use its full PBS ID.

```bash
rev=21b8e04f7924b710eeb941ec81ed70043a49fc3a
driver=1e30ffd307bfa2d649c2acdde3aa6a5cce257671
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_rules.pbs
ref=317302.bcm11
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB="$ref" rust/pbs/domain_pair_states.pbs
python3 -B rust/reports/9dq/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dq rust/pbs/archive_checks.pbs
```

### Owner release and free changes

Use [9dr](reports/9dr/README.md) for free and coupled changes with bond
competition, rollback and cumulative observations. To test a newer
revision, replace both hashes with the same full commit.

```bash
rev=bd752e36c5acf1b5e065c8e49b1f62ca6dbbf078
driver=51944c262255b6052986565e17bcfba3ce26bdb7
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9dr/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dr rust/pbs/archive_checks.pbs
```

### Owner contacts

[9ds](reports/9ds/README.md) checks proposals, signed observations,
previous-channel histories and early continuations. For the earlier
216 segments only, substitute driver d639a8a25558c3852ac67162688265987da734e1.

```bash
rev=841f6eda9237d28ffb16eff5c82433f93589d4fd
driver=15cbbe2d74d39dac3a90a2ff08c9eda7b7903a91
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",CONTACT=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9ds/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ds rust/pbs/archive_checks.pbs
```

See [merging and joining signed observations](DOWNSTREAM.md#files-from-spatial-owners).

### Contact state ensemble

Use [9dt](reports/9dt/README.md) with the fixed
[protocol](reports/9dt/protocol.md). Check for three identical raw tables,
20 passing intervals and a complete 24,576-row table. Preserve all
outputs if the comparison fails. Run the archive replay through PBS.

```bash
rev=180d75c3804be87cf1465e2c1d916c45f01f192c
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_contact.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dr+9ds+9dt rust/pbs/archive_checks.pbs
```

### Owner population edits

[9du](reports/9du/README.md) checks independent sources, parent creation,
removals, state changes, observation labels and changing rank counts.
Use the following revision pair to reproduce the archived table.

```bash
rev=b2824c016937077b05e1b4885e713fba12289ac2
driver=9ff80ec1dfb21975502269aae58766ba58cc63db
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POPULATION=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9du/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9du rust/pbs/archive_checks.pbs
```

### Owner removal during release

[9dv](reports/9dv/README.md) checks free removals, both possible removed
endpoints, cross-domain rollback and sparse event logs.

```bash
rev=a8ec3a84bef3be446d81a979fb08927debe88ceb
driver=13b26fe8e2827732ee1203087a2c9cf838cb1503
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POPULATION=2 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9dv/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dv rust/pbs/archive_checks.pbs
```

### Parent placement with binding

[9dw](reports/9dw/README.md) uses independent regeneration of all placement
directions and a second pass over the shard histories. The controls repeat
the independent models on the same solver. Choose an available queue in
`Q` before each submission as described above.

```bash
rev=a2cae9fef9e538383ff876f5eaebd6e2ced0e747
driver=ad409f046401aceb8451d295d05548efbdc158aa
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POPULATION=3 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",POPULATION=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9dw/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9du+9dv+9dw rust/pbs/archive_checks.pbs
```

### Paired population statistics

[9dx](reports/9dx/README.md) uses the prespecified ten-update comparison.
The second submission repeats the contact controls. Choose an available
queue for each job. Use PBS for the full statistical replay.

```bash
rev=a09ee0567b0c3cb330b5823f757330dc93313ad6
qsub -q "$Q" -v REVISION="$rev",DYNAMIC=1 rust/pbs/domain_contact.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_contact.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dt+9dx rust/pbs/archive_checks.pbs
```

### Population exchange counts

[9dy](reports/9dy/README.md) repeats all three population cases and the
paired comparison. For each submission choose a currently available queue.

```bash
rev=3248d462cb788c8c3b84458f26c8bde51f46fa5f
qsub -q "$Q" -v REVISION="$rev",POPULATION=1 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",POPULATION=2 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",POPULATION=3 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",DYNAMIC=1 rust/pbs/domain_contact.pbs
python3 -B rust/reports/9dy/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dy rust/pbs/archive_checks.pbs
```

### Distributed schedule and rate edits

[9dz](reports/9dz/README.md) checks the native direction, previous
survival, signed observation and status of each periodic shard after
an ordered edit. The second driver retains the first set and adds seed 5.

```bash
rev=705f627a1d1d35658026a2a68de5d4740c5d026d
driver=e13483e4430c1a0bb376076e13a90acd6409651e
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=1 rust/pbs/domain_coupled.pbs
driver=c9cbf87e46f960552150f8c26ab4fa6baf2cb837
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9dz/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9dz rust/pbs/archive_checks.pbs
```

### Ordered additions and contact retirement

[9ea](reports/9ea/README.md) validates point batches against existing
groups, independently replays each draw and checks all output types.
[9eb](reports/9eb/README.md) includes ordered disabling of the reverse
direction with one or two added templates. Its first job uses 317146
and 317163 from [9dc](reports/9dc/README.md). After it succeeds, use its
full PBS ID in the second submission. Choose the queue at each submission.

```bash
rev=a255e9a386a2a29a5535e0659062f39a8d65ede0
driver=510b9a02467d0960f452772d12e570cf8095241d
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=2 rust/pbs/domain_coupled.pbs
rev=a1bed475c828570238b818ebeb93f1879f7051cb
qsub -q "$Q" -v REVISION="$rev" rust/pbs/contact_edits.pbs
serial=317393.bcm11
qsub -q "$Q" -v REVISION="$rev",SERIAL_JOB="$serial" rust/pbs/contact_edits.pbs
python3 -B rust/reports/9ea/check.py
python3 -B rust/reports/9eb/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ea+9eb rust/pbs/archive_checks.pbs
```

### Reactivating contact directions

[9ec](reports/9ec/README.md) preserves the 9dz and 9eb controls. Repeat
the native job first, then use its new ID for the parallel segments.
The distributed suite runs independently.

```bash
rev=4726652b0cf37da32851014fb06a2eb5c310f609
qsub -q "$Q" -v REVISION="$rev" rust/pbs/contact_edits.pbs
serial=317402.bcm11
qsub -q "$Q" -v REVISION="$rev",SERIAL_JOB="$serial" rust/pbs/contact_edits.pbs
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9ec/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ec rust/pbs/archive_checks.pbs
```

### Rigid bodies with multiple state conditions

[9ed](reports/9ed/README.md) checks three to seven sites. The 316507
control already includes the endpoint correction from #88.

```bash
rev=632e036da58c672235edcb22fe84933479a0a470
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_binding rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_release rust/pbs/site_switch.pbs
rev=69d9090970fe07886a3b6d823ba6c5a52dad6945
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=wide_states rust/pbs/site_switch.pbs
python3 -B rust/reports/9ed/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ed rust/pbs/archive_checks.pbs
```

### Order after whole-body removal

[9ee](reports/9ee/README.md) uses the reference directory of 316507.
The diagnostic reference is built in a separate job directory. After
that job succeeds, pass its actual ID as the source for the paired runs.

```bash
rev=cf2d89b064179d1641c773c2bfa3d2c79510e6f5
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_population rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_population,STATE_REFERENCE=1 rust/pbs/site_switch.pbs
rev=84cb4d0eece2d14b47688155d934410492d5540b
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=wide_population rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=wide_population,STATE_REFERENCE=1 rust/pbs/site_switch.pbs
diagnostic=317429.bcm11
rev=cf3dec73f69fc6c22661a054581c78345216dd10
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB="$diagnostic",SUITE=wide_origin rust/pbs/site_switch.pbs
python3 -B rust/reports/9ee/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ee rust/pbs/archive_checks.pbs
```

### Compartment state transfer

[9ef](reports/9ef/README.md) uses the regular C++ reference for two
spectators. For the extra switch, rebuild a private diagnostic copy
using the same revision. Keep its digest separate from 316507. Select
an available queue in Q after checking PBS availability.

```bash
rev=e09441ac9f574c5b3a2d5abd5ee10372c7aac644
ref=316507.bcm11
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB="$ref",SUITE=compartment_states rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB="$ref",SUITE=compartment_switch,TRANSFER_REFERENCE=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9ef/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ef rust/pbs/archive_checks.pbs
```

### Mixed-width assembly additions

[9eg](reports/9eg/README.md) retains the two-site controls and adds
a state change on each new type. Select an available queue in Q. The
sphere runs also need the serial sphere reference from 311745.

```bash
rev=032c3192d1a665c8d14b07f81d14e158ef3b6973
for suite in body_add sphere_add wide_add wide_sphere_add; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE="$suite" rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9eg/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eg rust/pbs/archive_checks.pbs
```

### Conditional rigid product rates

The [shared rates](reports/9eh/README.md) use the 316507 reference
without a diagnostic patch. A result of `reject` applies to the eight
cases above the allowed relative difference.

```bash
rev=594013f2484185b89ada6b444f5db05030d4f72a
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=wide_rates rust/pbs/site_switch.pbs
python3 -B rust/reports/9eh/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eh rust/pbs/archive_checks.pbs
```

### Encounters after a competing join

[9ei](reports/9ei/README.md) compares against fresh runs as well as
the restart suffix. Both jobs require the two reference executables.

```bash
rev=3e958356a992cd8650f1a5c4f965477206dd070e
for suite in conditional_join join_history; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE="$suite" rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9ei/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ei rust/pbs/archive_checks.pbs
```

## Rigid body rate changes

[9ej](reports/9ej/README.md) covers 196 histories and 20 explicit
ambiguity diagnostics. From the repository root, compare the queues
before each submission and set Q to the chosen available queue.

```bash
rev=4f6a4162b1f80b361072a3ec4498fa33a5c5ccaf
for suite in conditional_edits rigid_rates wide_add wide_sphere_add; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE="$suite" rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9ej/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ej rust/pbs/archive_checks.pbs
```

To repeat the release-mode import with the checked-out solver,
use the completed `conditional_edits` job. Replace the ID on a rerun.
The list has one repository-relative path per line. Here the input
file is from the original writer, so both edits follow the import.

```bash
d=target/pbs/317520.bcm11/box-two-123-repeat
list=$(mktemp target/ordered-rates.XXXXXXXX)
printf '%s\n' "$d/first" "$d/second" >"$list"
qsub -q "$Q" -v INPUT="$d/model.inp",IMPORT_CPP="$d/RESTARTS/restart1.dat",CPP_RNG="$d/RESTARTS/rng_state1",CPP_STAGE=0,ADD_LIST="$list",UNTIL=2,EXPORT_CPP=1 rust/pbs/run.pbs
```

Keep the list until the job ends. Expect the bond counts to change from
one to two and a BR1 record in `DATA/restart.dat`.

## Interleaved rigid body changes

The [9ek comparison](reports/9ek/README.md) uses regular and spherical
reference binaries. Select Q from the five eligible queues as above.

```bash
rev=1bdcbc7c7fadabda0d0f1c6e7240c03bac8c39f4
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=rigid_sequence rust/pbs/site_switch.pbs
python3 -B rust/reports/9ek/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ek rust/pbs/archive_checks.pbs
```

Check both return columns and both checkpoint digests. The archive
compares the saved runs before and after each correction, including
the slot-4 site separation and the two step-9 cancellations.

## Repeated surface additions

Run the [9el grid](reports/9el/README.md) with the two serial reference
jobs. The fresh control starts four types together. The native control
compares three successive cuts with a direct addition at step 3, then
checks the separate schedule with additions at steps 3, 5 and 7.

```bash
cargo test --offline --locked -j1 --test surface_add -- --test-threads=1
rev=e73b2c8a39a42f13ac9d9543c216cdfea15bd9da
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=surface_sequence rust/pbs/site_switch.pbs
python3 -B rust/reports/9el/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9el rust/pbs/archive_checks.pbs
```

Compare both surface tables and their checkpoint digests. Six of the
eight near-surface starting conditions are bound at step 3. The two
others remain useful free controls.

## Serial surface additions

[9em](reports/9em/README.md) keeps the corrected reader and a historical
spherical reader separate. Compare the two legacy columns with each
other and the four current columns with the uninterrupted trajectories.

```bash
rev=502eece93a3ba27ffa9b1c431b8fa22416b48f48
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=surface_exchange rust/pbs/site_switch.pbs
python3 -B rust/reports/9em/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9em rust/pbs/archive_checks.pbs
```

The focused test `spherical_dummy_can_retain_its_pre_projection_center_after_capture`
uses the original step-3 text and binary stream from 317563. To repeat
its negative controls without PBS, run the surface_add test command above.

## Interleaved surface rate changes

[9en](reports/9en/README.md) compares a reference and a separate build
with the finite release limit for #179. The original exits 1 after
writing all 64 rows. Require exactly 14 first-return differences at
step 2, all for A already on the surface. The diagnostic must pass
all 64 rows. The two Rust digest columns must match the original table.

```bash
rev=7d851e6bb72d017ce14f4f67a41b99363dfc667d
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_rates rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_rates,SURFACE_REFERENCE=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9en/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9en rust/pbs/archive_checks.pbs
```

## Dual surface captures

Use [9eo](reports/9eo/README.md) to compare the two independent
captures with an unchanged rate, a replacement and a stop followed
by reopening. Select an available queue for each submission. Start
with the successful serial reference 316507.bcm11. The first command
shows group 1. Repeat with GROUP=2, 3 and 4 to generate all new
C++ controls in separate jobs. The faster replay command reuses
317583–317586 only when the input and paired return files match.
If the original directories are unavailable, use the four fresh groups.

```bash
rev=415cceb919fe5b3a0cbc5affa85fb8ac11e26ea0
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_contacts,GROUP=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_contacts,CONTACT_REPLAY=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9eo/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eo rust/pbs/archive_checks.pbs
```

Do not count an exit 1 as passing. For 415cceb the exact replay ends
with `AssertionError: 27`. The independent verifier must pass with
the documented five first-coordinate differences, identical counts
and MT states, and six successful post-join imports. It checks the
historical jobs in the report.

## Surface rates before adding species

[9ep](reports/9ep/README.md) checks the single-type writer, release
pulse, rate changes and three species additions. Reproduce the
original reader and the one-line diagnostic separately.

```bash
rev=ad83102578897e3b99694cdac7384afba7d31620
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_prefix rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_prefix,SURFACE_REFERENCE=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9ep/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eo+9ep rust/pbs/archive_checks.pbs
```

The original test exits 1 at 22/32. Only held anchors differ on the
step 4 release pulse. The diagnostic exits 0. To repeat the later
solver test use the 415cceb revision above with the same diagnostic.

### Spherical rod clusters

[9eq](reports/9eq/README.md) separates the 51 initial and selected
rings from 24 threshold controls. Pick an available queue in `Q`
for each submission. The 316507 reference and 311745 sphere control
must be present. Repeat the first two commands with `RING_SET=all`
for the 51 rings. All four jobs retain a strict XYZ assertion and
are expected to exit 1. The archive test checks the specific differences
and the exact production traces independently.

```bash
rev=7a842c72387b28d7bb1b0376a5a1e3078350b622
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_cluster,TRACE_CLUSTER=1,RING_SET=threshold,RING_SPLITS=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=surface_cluster,TRACE_CLUSTER=1,RING_SET=threshold,RING_SPLITS=1,SURFACE_REFERENCE=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9eq/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eq rust/pbs/archive_checks.pbs
```

Omit `TRACE_CLUSTER`, `RING_SPLITS` and `SURFACE_REFERENCE` to reproduce
the uninstrumented runs at 3888297. The reported zero counters in
that configuration mean no tracing was requested.

## Four-type surface turnover

[9er](reports/9er/README.md) uses three release profiles and four seeds in
the box and on the sphere. The optional CYCLE_SOURCE directory adds a
v10 replay and a C++ self restart at each cut. Keep the older job with
its original model, starts, numbered restarts, events and MT files.
Without that directory omit CYCLE_SOURCE to rerun just the independent
simulations and native and cross-language cuts. The historical strict
driver exits 1 on #193 and #194. The archive check tests those expected
differences explicitly. Select an available queue for each PBS run.

```bash
python3 -B rust/reports/9er/check.py
REV=730ff3181dc3d4aa4206fc268f8c0299dff9685b
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$REV",REFERENCE_JOB=316507.bcm11,SUITE=surface_cycles,CYCLE_SOURCE=317661.bcm11 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9er rust/pbs/archive_checks.pbs
```

Setting COLLECT=1 on the 9er archive job writes the reconstructed
tables to its own 9er directory for comparison. The default compares
them with the recorded table hashes in the repository.

## Planar carrier and contact replay

[9es](reports/9es/README.md) extends the previous comparison with
planar sites. For the 9eo replay keep the original jobs 317583–586.
An unchanged C++ input pair may reuse the archived output. Changed
inputs rerun the reader inside PBS. Set Q for each submission after
checking the queues.

```bash
python3 -B rust/reports/9es/check.py
REV=d87fbbee9c10e0b47cc7f44a71acd6c1f4f25738
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$REV",REFERENCE_JOB=316507.bcm11,SUITE=surface_cycles,CYCLE_SOURCE=317661.bcm11 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$REV",REFERENCE_JOB=316507.bcm11,SUITE=surface_contacts,CONTACT_REPLAY=1,GROUP=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9es+9eo rust/pbs/archive_checks.pbs
```

Repeat the contact command for groups 2, 3 and 4. Expect the strict
differences in #181, #183 and #194. The archive checker explicitly
verifies these cases separately from matches.

## Three surface rate changes

[9et](reports/9et/README.md) compares 64 rate schedules with the
original reader and three job-local diagnostic builds. Select a queue
for each job. These commands use the driver with the relink check.
In order the expected strict scores are 46, 62, 48 and 64 of 64.
Set TIMELINE_PILOT=1 for eight cases. For the independent fixed-rate
test repeat the 9es cycles command with CENTER_REFERENCE=1 and this
revision. The strict score is 48/48. The archive command verifies
the original outputs, including the two earlier unmodified readers.

```bash
python3 -B rust/reports/9et/check.py
REV=b29cbd0e61222a3b2383796bac855ef908d2f827
BASE="REVISION=$REV,REFERENCE_JOB=316507.bcm11,SUITE=surface_timeline"
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE" rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",SURFACE_REFERENCE=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CENTER_REFERENCE=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",SURFACE_REFERENCE=1,CENTER_REFERENCE=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9et rust/pbs/archive_checks.pbs
```

## Limited surface capacity

[9eu](reports/9eu/README.md) compares the first full or most occupied
step and the next increase in the number of free sites. These jobs
include native files and both directions of serial exchange. Select
a queue with enough free CPUs before each submission. Repeat the three
commands with REV=71a3423d2c5209123b0be45f2ef471a3076fba45 and rebuild
BASE to compare the [reflection offset](reports/9ev/README.md).
The two archive jobs use the original output directories.

```bash
python3 -B rust/reports/9eu/check.py
python3 -B rust/reports/9ev/check.py
REV=380463a10f2b5c5348cba0f0b8d756c056c31b1d
BASE="REVISION=$REV,REFERENCE_JOB=316507.bcm11,SUITE=surface_capacity,CAPACITY_EXCHANGE=1"
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=small rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=turnover rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=placement rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9eu rust/pbs/archive_checks.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ev rust/pbs/archive_checks.pbs
```

## Repeat the spherical rod clusters

For [9ew](reports/9ew/README.md) use the same two commands as in
[spherical rod clusters](#spherical-rod-clusters) with
`rev=71a3423d2c5209123b0be45f2ef471a3076fba45`. Run each with
RING_SET=threshold and RING_SET=all. The threshold job with
SURFACE_REFERENCE=1 now passes 24/24. The strict assertion reports
0/24 on the original threshold test, 1/51 for the stock rings and
31/51 for the reflected rings. The archive checker verifies all
75 cases against their recorded counts, coordinates, random streams
and geometry. It also checks all the native and serial continuation
files, including 56 unmarked imports.

```bash
python3 -B rust/reports/9ew/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ev+9ew rust/pbs/archive_checks.pbs
```

## Single-rule competition and carrier motion

[9ex](reports/9ex/README.md) uses caae797 for v8 and v22.
[9ey](reports/9ey/README.md) uses a20615c for v43 and v22.
Select an available queue in Q before each job. Repeat the first
three submissions with REV=caae79712504da2a1eff1d00d66f20e11342fb6a
and rebuild BASE. Each submission ends with a strict comparison.
Both revisions pass all three grids. See the [earlier rate prefix
checks](reports/9ep/README.md) for the separate #179 control.

```bash
REV=a20615c4a24a6bd64d1dbec28d01cf79a078f49e
BASE="REVISION=$REV,REFERENCE_JOB=316507.bcm11,SUITE=surface_capacity,CAPACITY_SINGLE=1,CAPACITY_EXCHANGE=1"
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=small rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=turnover rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:30:00 -v "$BASE",CAPACITY_GRID=placement rust/pbs/site_switch.pbs
python3 -B rust/reports/9ex/check.py
python3 -B rust/reports/9ey/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ex+9ey rust/pbs/archive_checks.pbs
```

The deterministic [worker controls](reports/9ez/README.md) need
four CPU slots on one host and the same Open MPI and offline Cargo
dependencies as the hybrid solver. Run both with the second driver
revision for all coordinate checks. To reproduce the first job as
archived, use 03b6f41425f4310b0da6e3329525f6407cbc64ca without
SURFACE_FRAMES. For the contact replay repeat the GROUP command
for 2, 3 and 4. This reuses 317583–586 and takes up to 30 minutes
per group. Expect one difference in group 1 and two in group 4.

```bash
REV=2e00ad1c77f6e7e0848ee95e5b43f8bad6cb4e78
qsub -q "$Q" -v REVISION="$REV" rust/pbs/surface_workers.pbs
qsub -q "$Q" -v REVISION="$REV",SURFACE_FRAMES=1 rust/pbs/surface_workers.pbs
REV=71a3423d2c5209123b0be45f2ef471a3076fba45
qsub -q "$Q" -l walltime=00:30:00 -v REVISION="$REV",REFERENCE_JOB=316507.bcm11,SUITE=surface_contacts,CONTACT_REPLAY=1,GROUP=1 rust/pbs/site_switch.pbs
python3 -B rust/reports/9ez/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ez rust/pbs/archive_checks.pbs
```

### Distributed dimer rotation

Select a currently available PBS queue in `Q`. Keep the original
nonrotating [three-rule check](reports/9dj/README.md) when running the
[two rotation variants](reports/9fa/README.md). The separate P11 job
runs all three layouts of the [registered ensemble](reports/9fb/protocol.md).
Use the same candidate revision for all jobs during a release check.

```bash
rev=3ddcdf92a0d1071c76ab551919072c9d72687f08
for mode in both one none; do
    qsub -q "$Q" -v REVISION="$rev",ROTATE="$mode" rust/pbs/domain_rules.pbs
done
qsub -q "$Q" -v REVISION=7dda7002a95206c0886c3d9bea22083bbedcad4b rust/pbs/domain_rotation.pbs
python3 -B rust/reports/9fa/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fa+9fb rust/pbs/archive_checks.pbs
```

The last job replays the original PBS results. For a checkout without
the PBS tree, both reports include independent checks of their archived
tables. Omit the path argument to each `check.py`.

### Distributed planar and mixed point pairs

Select a currently available queue in `Q`. For a new candidate use its
full revision throughout. These commands reference the original jobs.

```bash
for mode in flat combined; do
    qsub -q "$Q" -v REVISION=1d5f977cd0acf3321d18b929a279647f96b59916,PLANES="$mode" rust/pbs/domain_rules.pbs
done
qsub -q "$Q" -v REVISION=08c718736106346d1d86aca01cd5404bf439dcbd rust/pbs/domain_planes.pbs
for kind in combined flat rotation bulk; do
    qsub -q "$Q" -v REVISION=8c31e49c55accf602c9e8e0858795d970b59e803,EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1,POINTS="$kind" rust/pbs/domain_output.pbs
done
for stage in 9fc 9fd 9fe; do
    python3 -B "rust/reports/$stage/check.py"
done
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fc+9fd+9fe rust/pbs/archive_checks.pbs
```

The [trajectory checks](reports/9fc/README.md) and
[output comparisons](reports/9fe/README.md) passed. The [9fd ensemble](reports/9fd/README.md)
exits with status 1 after writing all observations. The mixed free R
interval crosses the lower limit. Examine the final log and all 28
rows in `intervals.tsv`. Preserve this failed decision under #208.
The archive job rechecks the recorded decision and all raw particle
measurements. Its own status describes reproduction of the evidence.

### Free surface displacement diagnostic

The [9ff study](reports/9ff/README.md) uses the 9fd mixed input and
a different, fixed cohort. Leave the [original decision](reports/9fd/README.md)
unchanged. Both analyses are required when evaluating #208.

```bash
qsub -q "$Q" -v REVISION=a88834bdd4f33490ac63ed714ca49ef720aa2202 rust/pbs/domain_lateral.pbs
python3 -B rust/reports/9ff/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ff rust/pbs/archive_checks.pbs
```

The first job verifies the input digests and runs the new sample.
The last job reads the original PBS files, decompresses the tracked
measurements and repeats the 21 tests.

### Distributed axial trajectories

Use an available four-slot node for [9fg](reports/9fg/README.md).
The first job runs the solver. The second command verifies the saved
table. The final job replays the original outputs from 317906.

```bash
qsub -q "$Q" -v REVISION=b9e201caec20c34c97c882d9ed3312522e27bac7 rust/pbs/domain_fibers.pbs
python3 -B rust/reports/9fg/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fg rust/pbs/archive_checks.pbs
```

For new results call `matrix(job, out)` from
[measure.py](reports/9fg/measure.py) in a PBS job with the new result
directory and a writable text stream. Compare the full table with
[tracks.tsv](reports/9fg/tracks.tsv).

### P11 axial and axial–bulk pairs

The [9fh protocol](reports/9fh/protocol.md) uses 32,768 seeds per model.
Keep the combined layout outputs and decision table. The original
weighted threshold failure and the separate Python formula correction
are recorded in [9fh](reports/9fh/README.md).

```bash
rev=10f305459ebdab0977e1b78cc8f70454b8bc6635
qsub -q "$Q" -v REVISION="$rev" rust/pbs/domain_fiber.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/fiber_modes.pbs
qsub -q "$Q" -v REVISION="$rev",FIBER_LINES=1 rust/pbs/fiber_modes.pbs
python3 -B rust/reports/9fh/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fh rust/pbs/archive_checks.pbs
```

The archive job repeats the distribution tests and per-seed reconstruction
and compares the original MPI rows, all 352 earlier segment summaries
and the 9fd plane results. Run the full comparison on PBS.

### Distributed axial output

The [9fi controls](reports/9fi/README.md) use the same event, snapshot
and sparse modes as 9fe. Use a current tested revision for regression.
The historical driver is shown below.

```bash
rev=7f000ec26ecd8d3cd5054905ad25593625166da2
qsub -q "$Q" -v REVISION="$rev",POINTS=axial,EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1 rust/pbs/domain_output.pbs
qsub -q "$Q" -v REVISION="$rev",POINTS=axial_bulk,EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1 rust/pbs/domain_output.pbs
python3 -B rust/reports/9fi/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fe+9fi rust/pbs/archive_checks.pbs
```

### Distributed spherical points

Use a free queue from the five allowed queues for each job. Set
`Q` after checking `qstat -Q` and `pbsnodes -av`. Start from the
repository root. The first two jobs include the slower binding control.

```bash
qsub -q "$Q" -v REVISION=91fcebe0a64e6c23b461e3c8d6ac8489f518dbae,SPHERE=1,ROTATE=both rust/pbs/domain_rules.pbs
qsub -q "$Q" -v REVISION=91fcebe0a64e6c23b461e3c8d6ac8489f518dbae,SPHERE=1,ROTATE=one rust/pbs/domain_rules.pbs
qsub -q "$Q" -v REVISION=69f9cdf0775340fd225f1ab6fddae57c368e92a3,EVENT_LOG=1,SNAPSHOTS=1,SPARSE=1,POINTS=sphere rust/pbs/domain_output.pbs
qsub -q "$Q" -v REVISION=a87f866072ae95f2daa77f82bc0d22f01463e1b0 rust/pbs/domain_sphere.pbs
qsub -q "$Q" -v REVISION=337ee2f1993b1ace149b459854ce648d684bb18a,POPULATION=1,SPHERE=1 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION=337ee2f1993b1ace149b459854ce648d684bb18a,POPULATION=3,SPHERE=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9fl/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fj+9fk+9fl rust/pbs/archive_checks.pbs
```

Archive checks use the original job IDs. For new runs compare [motion
and output](reports/9fj/README.md), [near-wall statistics](reports/9fk/README.md)
and [population changes](reports/9fl/README.md) using the new job logs
and tables. Keep the 9fd result in #208 when comparing shared drivers.

### Spherical point additions

Choose `Q` per job as in [the spherical point controls](#distributed-spherical-points).
The two serial exchanges use the existing 311745 sphere reference.
Use the solver revision for the two regular checks and the driver
revisions for the expanded suites.

```bash
rev=d849d1b034cc2ccc4848e44c104b647daf1afba4
qsub -q "$Q" -v REVISION="$rev" rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/functional.pbs
rev=5c6cabb4521d6b6b270acf0ae75b1ab9990d6901
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2,SPHERE=1 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2 rust/pbs/domain_coupled.pbs
rev=00a83c01e0a96d08c0458f0aa78510a39983dba4
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SPHERE=1,SUITE=point_add rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SPHERE=1,SUITE=dynamic_add rust/pbs/site_switch.pbs
python3 -B rust/reports/9fm/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fm rust/pbs/archive_checks.pbs
```

The last command checks the original files. For new job IDs compare
the new tables to [9fm](reports/9fm/README.md). Include both the
MT19937 cursor and the words when checking native states.

### Constrained point additions

Choose the currently available queue for each job as in [the spherical
controls](#distributed-spherical-points). These revisions reproduce
the [9fn](reports/9fn/README.md) mixed return and the two distributed
runs. Use the unmodified reference from 316507. To compare the
original failure, substitute 834761a942cefe4aba57dce0a694903c4bfa0f5f
in the first command that uses the reference.

```bash
rev=214968a41ef9f0b4f292cd651bb64264b0269163
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2,CONSTRAINT=flat rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2,CONSTRAINT=combined rust/pbs/domain_coupled.pbs
rev=1a50cacb758b9067127b24f437f3a1c6c7af47cd
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=point_add,CONSTRAINT=combined rust/pbs/site_switch.pbs
python3 -B rust/reports/9fn/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fn rust/pbs/archive_checks.pbs
```

Archive checks compare the original jobs. A new run must match the
full set of layouts, per-case prefix comparisons and merged file
digests. For the two negative controls retain the assertion messages
and the rows written before the coverage check.

### Axial point additions

Select an idle allocated queue for each command. The three axial
exchanges and one mixed plane control use the same reference as 9fn.
Set `REVISION` to the full current hash for a candidate replay.
These commands use the [9fo](reports/9fo/README.md) revisions.

```bash
rev=e5cecf65ca9d5a6f1672e2b55d6b341665d56a3f
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2,CONSTRAINT=axial rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",CONTINUATION=2,CONSTRAINT=axial_bulk rust/pbs/domain_coupled.pbs
rev=33f5fd7a1970a67bd4453d11c530144909cb109c
for kind in axial axial_bulk bulk_axial combined; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=point_add,CONSTRAINT="$kind" rust/pbs/site_switch.pbs
done
for suite in independent transfer; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE="$suite" rust/pbs/site_switch.pbs
done
qsub -q "$Q" -v REVISION="$rev" rust/pbs/fiber_modes.pbs
python3 -B rust/reports/9fo/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fo rust/pbs/archive_checks.pbs
```

The archive also rechecks the 9fg matrix, the narrow box failures,
the first return differences and the corrected same-parent comparisons.

### Point edit worker replay

Select the least busy eligible queue for each submission. The [four
worker sets](reports/9fq/README.md) each need four cores. Use the
following revision for the archived matrix. Repeat the loop with the
candidate hash to compare new output. The table has 22 rows per
scenario, 1,056 rows for axial and 704 for each other set.

```bash
rev=f10c0272eb38c99e760ae2bb759486a76328a064
for group in plane axial sphere offset; do
    qsub -q "$Q" -v REVISION="$rev",POINT_SET="$group" rust/pbs/point_workers.pbs
done
python3 -B rust/reports/9fq/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fq rust/pbs/archive_checks.pbs
```

### Compartment transfer position

Use the reference in 316507 and the [9ef diagnostic](#compartment-state-transfer)
only for the destination switch. Each [9fr](reports/9fr/README.md)
job records 32 scenarios. For the two failing last-position imports
substitute 38934f907b695309af145d036b7cacf06eb98d53.

```bash
rev=429a0cd34a1214e6ec4f5b2b388a8b67aa73dc16
for layout in first middle last only; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_states,COMPARTMENT_LAYOUT="$layout" rust/pbs/site_switch.pbs
done
for layout in first middle last only after_switch; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_switch,COMPARTMENT_LAYOUT="$layout",TRANSFER_REFERENCE=1 rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9fr/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fr rust/pbs/archive_checks.pbs
```

The archive commands validate the original job IDs. Compare a new run
with the expected forward and transmission IDs in positions.tsv.

### Small compartment templates

Use the standard [316507 reference](reports/9bt/README.md) for the [9fs](reports/9fs/README.md) comparison. Repeat
with 1bc0158d475414c45a79d07641ea541e7a82845d and
8bb69b98ee6b8f3da48c3689ee916f9a0a3e9799 to reproduce the earlier
53 and 5 failures. Compare transit.tsv with the matching archived file.
The archive job reads the historical PBS directories.

```bash
rev=b2a26bd9b12befa162a98baa1639d3439ef3d680
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_transit rust/pbs/site_switch.pbs
python3 -B rust/reports/9fs/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fs rust/pbs/archive_checks.pbs
```

### Interleaved assembly switches

For [9ft](reports/9ft/README.md), 6dbda7aec6d08eb460107ad7a7ae873e5aab81a4
reproduces the old switch IDs for all five layouts. The two-switch
tests assume one free switch per particle per step.

```bash
rev=de0aadb210afc3cb73ce7c5fbce0f05e07d5626f
for layout in switch_first switch_after_transfer switch_middle switch_pair switch_reverse; do
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_switch,TRANSFER_REFERENCE=1,COMPARTMENT_LAYOUT="$layout" rust/pbs/site_switch.pbs
done
rev=1c3828a08d2c4f9af81716cee514ab9915fc3af2
for early in 1 0; do
    for step in 1 3; do
        qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=state_release,SWITCH_BEFORE_PAIR="$early",RELEASE_SPLIT="$step" rust/pbs/site_switch.pbs
    done
done
python3 -B rust/reports/9ft/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ft rust/pbs/archive_checks.pbs
```

### Rigid state observations

For [9fu](reports/9fu/README.md) use a normal 316507 reference.
The eight jobs vary declaration order, cut and target state.
The archived tables also retain unobserved-switch controls.

```bash
rev=d916b61c41ce4f525a70ac55c4306a0f9e7e1374
for early in 0 1; do
    for step in 1 3; do
        for first in 0 1; do
            qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=assembly_observables,SWITCH_BEFORE_PAIR="$early",RELEASE_SPLIT="$step",SWITCH_TO_FIRST="$first" rust/pbs/site_switch.pbs
        done
    done
done
python3 -B rust/reports/9fu/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fu rust/pbs/archive_checks.pbs
```

### Observing added rigid bodies

For [9fv](reports/9fv/README.md) use the same C++ reference as 9fu.
Run the unlabelled control without `RIGID_LABELS`. The archived check
uses 318150 as that control.

```bash
rev=a89a1134453b48970036d8d1bb78edb175f0bc55
for labels in distinct shared overlap; do
    qsub -l walltime=00:25:00 -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=rigid_sequence,RIGID_LABELS="$labels" rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9fv/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fv rust/pbs/archive_checks.pbs
```

### Rigid worker replay

[9fw](reports/9fw/README.md) exercises checkpoints through worker
changes. The same launcher repeats the axial point suite in 318200.
Use 84e0d5d or later for the separate two-site release comparisons.

```bash
rev=b8b0c72e1b58d65a0a3da1613d46bc8046c03ed4
for group in rigid_release rigid_edits rigid_transfer rigid_transit axial; do
    qsub -q "$Q" -v REVISION="$rev",POINT_SET="$group" rust/pbs/point_workers.pbs
done
python3 -B rust/reports/9fw/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fw rust/pbs/archive_checks.pbs
```

### Observed compartment switches

Use the [9fx](reports/9fx/README.md) matrix with the diagnostic copy
of reference 316507. Omitting `TRANSFER_REFERENCE=1` for the first
row repeats 318210 and the ten known #167 failures.

```bash
rev=f3d8a7118b8f4bdcbf6131eb89fa2fe44da64f35
for args in "distinct pair 2" "shared reverse 3" "overlap pair 1" "distinct reverse 4" "shared pair 1" "overlap reverse 3"; do
    read -r labels order cut <<<"$args"
    qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_switch,COMPARTMENT_LAYOUT="switch_$order",COMPARTMENT_OBSERVE="$labels",TRANSFER_SPLIT="$cut",TRANSFER_REFERENCE=1 rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9fx/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fx rust/pbs/archive_checks.pbs
```

### Whole-body observations

Use [9fy](reports/9fy/README.md) to repeat both references against the
same set of stateful bodies. The empty label setting in the final job
repeats 318226.

```bash
rev=c1e7c116cabf442a6f6c03a1f16d67cb9992ec5a
common="REVISION=$rev,REFERENCE_JOB=316507.bcm11,SUITE=wide_population"
for labels in distinct shared overlap all; do
    qsub -l walltime=00:25:00 -q "$Q" -v "$common,STATE_REFERENCE=1,BODY_LABELS=$labels" rust/pbs/site_switch.pbs
done
qsub -l walltime=00:25:00 -q "$Q" -v "$common,BODY_LABELS=distinct" rust/pbs/site_switch.pbs
qsub -l walltime=00:25:00 -q "$Q" -v "$common,STATE_REFERENCE=1" rust/pbs/site_switch.pbs
python3 -B rust/reports/9fy/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fy rust/pbs/archive_checks.pbs
```

### Planar serial controls

The [9fp report](reports/9fp/README.md) keeps the original timeouts and
the changed-rate comparison separate. For one matched-rate control, select
a queue as above. Repeat for seeds 1, 2, 7 and 123, cases history and
release, and orders rate-first and add-first. The short sample job reuses
the recorded returns of 318147 and 318053. Run it only when those folders
are available. Its second case has an independent 840-second deadline.

```bash
rev=694fcc45763b2f9a62fc4b7440f143a833d3648e
common="REVISION=$rev,REFERENCE_JOB=316507.bcm11,SUITE=point_add,CONSTRAINT=flat"
qsub -q "$Q" -l walltime=00:30:00 -v "$common,POINT_CASE=history,POINT_SEED=1,POINT_ORDER=rate-first,PLANE_RATES=moderate" rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=c8b18c9b6643a81f5c1f0c212716acaf3b2d9018 rust/pbs/plane_sample.pbs
python3 -B rust/reports/9fp/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fp rust/pbs/archive_checks.pbs
```

### Rigid source and removal observations

For [9fz](reports/9fz/README.md) repeat this single-case command with
BODY_SET set to bulk, dual and anchor. Use distinct and plain with cut 3
and shared with cut 1. Use the last two commands to check the archived
9fz results offline and then with retained PBS files.

```bash
rev=f59d9176cf3306bdfcc856eca7d590251320b304
common="REVISION=$rev,REFERENCE_JOB=316507.bcm11,SUITE=body_observables"
qsub -q "$Q" -v "$common,BODY_SET=bulk,BODY_LABELS=distinct,BODY_SPLIT=3" rust/pbs/site_switch.pbs
python3 -B rust/reports/9fz/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9fz rust/pbs/archive_checks.pbs
```

## Overnight regressions

[9ga](reports/9ga/README.md) pins the solver before the Kodiak shutdown.
For each stage, preserve the submitted job, test, queue, script and actual
variables in `rust/reports/$stage/queue.tsv`. Check `qstat -Q` and
`pbsnodes -av -F json` between submissions. Reuse matching inputs and
previously finished jobs on the same revision. The [receipts](reports/9ga/receipts.tsv)
give the actual walltime limit for every job. Use the full SHA of the
candidate as REVISION and keep DRIVER separate when testing a new harness.
The historical task inputs in the manifest identify the precise older
reference jobs. For a new run, replace dependencies created in this round
with the corresponding newly completed jobs. Verify the required files
and status before starting their consumers.

Capture accounting early and refresh while jobs run. Kodiak can retire
older entries before the last job ends. Retain the completed rows from
the previous output. Use a different filename for the new output and
verify it before updating the stored copy.

```bash
stage=9ga
folder="rust/reports/$stage"
python3 -B rust/reports/9ga/check.py "$folder"
python3 -B rust/tools/pbs_receipts.py "$folder/queue.tsv" --previous "$folder/receipts.tsv" | diff -u "$folder/receipts.tsv" -
```

For an active run, start the first accounting query without `--previous`.
Pass the previous output on each later query. After every job has reached
state F, save the completed table as `receipts.tsv`. To reproduce the raw
comparison on Kodiak, submit from a commit that includes the stage queue,
receipts and driver files. Stage 9ga used cde9343 for this check.

```bash
audit=$(qsub -q "$Q" -v DRIVER="$(git rev-parse HEAD)",STAGE="$stage",DETAIL=1 rust/pbs/overnight.pbs)
qstat -xf "$audit"
```

Wait for the job to finish. Compare these files with the recorded run.
No solver binaries are rebuilt by this collector. It reads the original
tables and replays the stored pair of historical binaries for the short
trimer case. The raw reference folders on Kodiak are required for that step.

```bash
tail -n 10 "target/pbs/$audit/job.log"
(cd "target/pbs/$audit/results" && sha256sum --quiet -c evidence.sha256)
cmp "target/pbs/$audit/results/evidence.sha256" "$folder/evidence.sha256"
```

### Spherical rigid turnover

[9ha](reports/9ha/README.md) uses the retained soluble-sphere reference.
Run the native grid with distinct, shared, overlap, all, and no BODY_LABELS
setting. BODY_CONTROL=birth adds the independent source-only comparison.
Both the full Rust runs and the splits use the same revision.

```bash
rev=6465d131cf84111e153cb7224f323a49d6ac934d
driver=9db45bcaa010461e97baa0b4b4d06cfccc6d800c
base="REVISION=$rev,DRIVER=$driver,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=wide_population,BODY_VOLUME=sphere"
qsub -q "$Q" -l walltime=00:20:00 -v "$base,BODY_CONTROL=native,BODY_LABELS=distinct" rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:20:00 -v "$base,BODY_CONTROL=birth,BODY_LABELS=distinct" rust/pbs/site_switch.pbs
python3 -B rust/reports/9ha/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9ha rust/pbs/archive_checks.pbs
```

### Replaying archived planar histories

The [9hb replay](reports/9hb/README.md) requires the retained 9fp inputs,
RESTARTS, DATA and return folders. Source and file digests are checked
before comparison. Run the numerical control with the later test revision.

```bash
rev=b6cc89878de0af253af332a2c93d6ada6566725a
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=plane_replay rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=9554c21cc267f9b54f50810b28b44dc664914b08,PLANE_SAMPLES=1 rust/pbs/physics_controls.pbs
python3 -B rust/reports/9hb/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hb rust/pbs/archive_checks.pbs
```

### Two-source declaration order

Use the [9hc matrix](reports/9hc/README.md) to repeat each combination.
Use DUAL_ORDER=reverse, middle or after. The BODY_LABELS and BODY_SPLIT
pairs are distinct/3, shared/1 and plain/5.

```bash
rev=2b0b5d5ef733eccdeaffb47f8db7a4fe40658383
base="REVISION=$rev,REFERENCE_JOB=316507.bcm11,SUITE=body_observables,BODY_SET=dual"
qsub -q "$Q" -v "$base,DUAL_ORDER=reverse,BODY_LABELS=distinct,BODY_SPLIT=3" rust/pbs/site_switch.pbs
python3 -B rust/reports/9hc/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hc rust/pbs/archive_checks.pbs
```

### Rigid turnover rate edits

[9hd](reports/9hd/README.md) uses two ordered rate changes at the
same cut. Check the queue and the reference path before submitting.
Repeat for `BODY_VOLUME=sphere` and for both volumes with
`,BODY_LABELS=all` appended to the variable list.

```bash
rev=ac2241a169717b9f858b7d61282aca22f8fe3c0e
qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=population_rates,BODY_VOLUME=box rust/pbs/site_switch.pbs
python3 -B rust/reports/9hd/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hd rust/pbs/archive_checks.pbs
```

The final command rereads 318546–318549. To compare a new run, use
`population_rates.tsv` from the matching volume and label selection.
Remove the job number and the final two derived columns from the
archived `rates.tsv` rows before comparing.

### Whole-body site order

[9he](reports/9he/README.md) uses `42fe1229f48ac6ee087cdf1681eae1e8cd7168a0`
for the solver. Use the current scripts with [#235](https://github.com/LifeWorks/GROOVE/issues/235)
for both inventories. Choose `Q` again before each submission. Repeat
the two pattern commands for `BODY_SET=dual` and `BODY_SET=anchor`.

```bash
rev=42fe1229f48ac6ee087cdf1681eae1e8cd7168a0
base="REVISION=$rev,REFERENCE_JOB=316507.bcm11,SUITE=body_observables"
qsub -q "$Q" -v "$base",BODY_SET=bulk,BODY_LABELS=distinct,BODY_SPLIT=3,BODY_PATTERN=reverse rust/pbs/site_switch.pbs
qsub -q "$Q" -v "$base",BODY_SET=bulk,BODY_LABELS=shared,BODY_SPLIT=1,BODY_PATTERN=rotate rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/suite.pbs
qsub -q "$Q" -v REVISION="$rev" rust/pbs/secondary.pbs
python3 -B rust/reports/9he/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9he rust/pbs/archive_checks.pbs
```

The last step checks the original raw files. The local command reads only
the committed summaries and the previous control tables.

### Offline overnight evidence

Each completed report with `raw.zip` contains one copy per distinct
file and the original queue, receipt, table and outcome indexes.
Retrieve one result by test name or numeric job ID. The reader verifies
its digest against the archived table or outcome. Keep the ZIP file and
the matching report directory together.

```bash
python3 -B rust/reports/9ga/pack.py 9ga --show domain_planes intervals.tsv
python3 -B rust/reports/9ga/pack.py 9ga --show 318379 job.log | tail -n 15
python3 -B rust/reports/9ga/check.py rust/reports/9ga
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGE=9ga,VERIFY=1 rust/pbs/overnight_archive.pbs
```

For a fresh archive of a committed report with all original files
present, omit `VERIFY=1`. The output appears in
`target/pbs/<job>.bcm11/raw.zip`. It covers all top-level TSVs in
`tables.tsv` plus every log and available source manifest in `outcomes.tsv`.
Keep native trajectories, binaries and checkpoint directories on Kodiak
for analyses that need them.

### Compartment rate edits

[9hf](reports/9hf/README.md) tests the two changes at steps 1 and 3
for transmission and both at step 1 for binding. Check the stock
reference in `target/pbs/316507.bcm11` first. Use an available queue
in `Q` and submit from the repository root.

```bash
rev=cef77aa34aa4ab20982f94020d8bfd64d5db1add
for group in transfer pair; do
  qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_rates,RATE_SET="$group" rust/pbs/site_switch.pbs
done
python3 -B rust/reports/9hf/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hf rust/pbs/archive_checks.pbs
```

The final two checks verify the archived observations. The fresh pair
job must still report a failure when it sees the #237 difference in the
return to C++. Compare `compartment_rates.tsv` from both jobs with
[rates.tsv](reports/9hf/rates.tsv). The same-side pair test includes an
existing bond and two different grids of pending encounters.

### Rigid rate changes across workers

[9hg](reports/9hg/README.md) takes two successive edits through
serial, Rayon, MPI and hybrid runners. Each of the three jobs builds
the binaries and selects 9hd or 9hf controls from its commit.

```bash
rev=a93e77343f0f847f53c796c02ddfa7c66a1caa6e
for group in turnover pair transfer; do
  qsub -q "$Q" -v REVISION="$rev",POINT_SET=rigid_rates_"$group" rust/pbs/point_workers.pbs
done
python3 -B rust/reports/9hg/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hg rust/pbs/archive_checks.pbs
```

The local check uses only committed files. The final PBS check also
reads the original directories of 318582–318584. Each fresh job
produces its own `rate_workers.tsv` under `target/pbs/<job>.bcm11`.

### Compartment release displacement

[9hh](reports/9hh/README.md) keeps both original #237 observations and
uses the same grids on the corrected solver. Run from the root on Kodiak,
with `Q` set to an available queue and the original 316507 reference.

```bash
rev=3bb953ac281d9c388709046b3db796500ab0fd4e
driver=240f6cda89b0fd17910909af3ffd212ccee5b201
for group in pair transfer; do
  qsub -q "$Q" -v REVISION="$rev",REFERENCE_JOB=316507.bcm11,SUITE=compartment_rates,RATE_SET="$group" rust/pbs/site_switch.pbs
  qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POINT_SET=rigid_rates_"$group" rust/pbs/point_workers.pbs
done
python3 -B rust/reports/9hh/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hh rust/pbs/archive_checks.pbs
```

The last job replays the unrounded poses with the original binaries of
318574 and 318836. It also reads 318572, 318840, 318843 and 318846.
The local checker needs only the repository.

### Pinned thread sweep

The [second round](reports/9gb/threads/queue.tsv) used the following
three supplemental jobs. The inputs for `threads.pbs` must both have
finished with exit 0. Use the same rule for `thread_results.pbs`.
Allow a single node with 64 available CPU slots for the middle job.
Refresh the queue choice at each stage.

```bash
rev=e3ef77584b45738c9e1bd97c50298064e72bfbf0
driver=eb067d1dc9a1a907defcfb8aa734fce2eec0c977
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver" rust/pbs/thread_build.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",RAYON_JOB=318623.bcm11,BUILD_JOB=318847.bcm11,MAX_THREADS=64 rust/pbs/threads.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",THREAD_JOB=318848.bcm11,MAX_THREADS=64 rust/pbs/thread_results.pbs
python3 -B rust/reports/8c938223ce1d/check_threads.py rust/reports/9gb/threads 64
```

For fresh dependencies replace the job IDs with those just returned by
PBS. Keep `REVISION` equal to the solver used for `rayon.pbs`. The
[saved timings](reports/9gb/threads/timings.tsv) contain all five timed
blocks of both kernels and the [restart checks](reports/9gb/threads/restarts.tsv)
cover growth and free diffusion in a box.

### Second overnight regression

[9gb](reports/9gb/README.md) ran on e3ef775. The [queue](reports/9gb/queue.tsv)
lists solver and driver separately. The offline check includes the separate
1–64 thread sweep and compares 31 additional tables against earlier PBS runs.
Use the saved raw archive for the original driver error in 318702 and the
replacement transfer results from 318808.

```bash
python3 -B rust/reports/9ga/check.py rust/reports/9gb
python3 -B rust/reports/9ga/pack.py 9gb --show 318702 job.log
python3 -B rust/reports/9ga/pack.py 9gb --show 318808 compartment_rates.tsv
python3 -B rust/reports/9ga/pack.py 9gb --show domain_planes intervals.tsv
```

### Unary rate replay

[9hi](reports/9hi/README.md) covers creation, removal and independent
state changes with successive rate declarations. Choose Q anew before
each submission. Use the original serial reference or replace its job ID
with a fresh build of the same executable. Repeat the bulk command for
`sphere` and both compartment commands for `switch_reverse`. Omit
`TRANSFER_REFERENCE` for stock C++. The archive checks below reopen the
original PBS jobs and need their output directories. Use the offline
checks without a PBS root on a fresh checkout.

```bash
rev=1818eb7e405cb87ac7cfc953ac3e589beb7ee008
driver=022859672f2efa99d8333f2a1e40659744498641
args="REVISION=$rev,DRIVER=$driver,REFERENCE_JOB=316507.bcm11"
qsub -q "$Q" -l walltime=00:20:00 -v "$args",SUITE=rigid_unary,UNARY_GROUP=box rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:20:00 -v "$args",SUITE=compartment_unary,UNARY_GROUP=switch_pair,TRANSFER_REFERENCE=1 rust/pbs/site_switch.pbs
qsub -q "$Q" -l walltime=00:20:00 -v "$args",SUITE=compartment_unary,UNARY_GROUP=switch_pair rust/pbs/site_switch.pbs
python3 -B rust/reports/9hi/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hi rust/pbs/archive_checks.pbs
```

### Unary rate workers

Select `population` changes to the existing soluble assembly or two
state changes inside the compartment as in [9hi](reports/9hi/README.md).
The [9hj worker table](reports/9hj/README.md) uses seeds 17 and 123
and compares the checkpoint immediately after the second change as
well as the final native state. Use each of `box`, `sphere`, `switch_pair`
and `switch_reverse` as the group. Refresh Q before each submission.

```bash
rev=1818eb7e405cb87ac7cfc953ac3e589beb7ee008
driver=cf4dd3c00c45a6c12fd2b70986c72a172df7079b
group=box
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POINT_SET=rigid_rates_unary_"$group" rust/pbs/point_workers.pbs
python3 -B rust/reports/9hj/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hg+9hj rust/pbs/archive_checks.pbs
```

### Point population rates

The [deterministic runs](reports/9hk/README.md) use `population_box` and
`population_sphere`. For [distributed runs](reports/9hl/README.md), repeat
both commands with `POINT_RATES=free`. Refresh Q before each submission.
The default archive checks use the original job directories. The
`PACKED=1` command needs only the Git checkout, including the rank archive.

```bash
rev=24b198b7c511a5b072802cc7c80bf42ccaa74e0e
worker=1aa6f2372b957bdb4ab33852e951d5a8d8ce25b3
domain=c049f6aabe0b2ff8a298477b64ff4d5a04906a5a
qsub -q "$Q" -v REVISION="$rev",DRIVER="$worker",POINT_SET=population_box rust/pbs/point_workers.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$worker",POINT_SET=population_sphere rust/pbs/point_workers.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$domain",CONTINUATION=1,POINT_RATES=bound rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$domain",CONTINUATION=1,POINT_RATES=bound,SPHERE=1 rust/pbs/domain_coupled.pbs
python3 -B rust/reports/9hk/check.py
python3 -B rust/reports/9hl/check.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hk+9hl rust/pbs/archive_checks.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hl,PACKED=1 rust/pbs/archive_checks.pbs
```

### Catalytic rate changes

Use `point`, `leading` and `trailing` in turn for the [serial grid](reports/9hm/README.md)
and [worker continuations](reports/9ho/README.md). Refresh Q before
each submission. For the serial reference use the original package
from 316507 or a new build of the same C++ baseline. Use both
`CONTINUATION=3` for [state changes](reports/9hn/README.md) and
`CONTINUATION=4` for [removals](reports/9hp/README.md). The first four
local checks read the tables. The first archive job below also uses
the original job directories. The second rebuilds both distributed
tables from the files in Git alone.

```bash
group=point
serial=8403bb8883b5332d994b10cc52a924bfeda33fa4
serial_driver=dc38f99d1b506767a4d8da2a1eafa2c0f976b133
args="REVISION=$serial,DRIVER=$serial_driver,REFERENCE_JOB=316507.bcm11"
qsub -q "$Q" -l walltime=00:20:00 -v "$args",SUITE=catalytic_rates,CAT_GROUP="$group" rust/pbs/site_switch.pbs
rev=59ecc369003abc0f2a907ec321ad5c788426f3d7
worker=c1ef21c768443e48e414eb8ae1efa43c6ee3caba
qsub -q "$Q" -v REVISION="$rev",DRIVER="$worker",POINT_SET=rigid_rates_catalytic_"$group" rust/pbs/point_workers.pbs
state=4aab26a886136029242df7a5e4edbacedfcd4e6f
removal=bedd5c8b6b57790d61db7454907c39678fbe6497
qsub -q "$Q" -v REVISION="$rev",DRIVER="$state",CONTINUATION=3 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$state",CONTINUATION=3,SPHERE=1 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$removal",CONTINUATION=4 rust/pbs/domain_coupled.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$removal",CONTINUATION=4,SPHERE=1 rust/pbs/domain_coupled.pbs
for stage in 9hm 9hn 9ho 9hp
do
    python3 -B "rust/reports/$stage/check.py"
done
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hm+9hn+9ho+9hp rust/pbs/archive_checks.pbs
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hn+9hp,PACKED=1 rust/pbs/archive_checks.pbs
```

### Complete planar grids

The [direct comparison](reports/9hq/README.md) uses the original
1.1e-5 absolute limit and labels each missing reference. The separate
density integral uses the existing 256, 512 and 1024 subdivision rule.
Require a change below 1e-8 between the two finest estimates. Apply
the Richardson correction (fine minus middle, divided by 15) and
require the Rust difference to be below 1e-9. Keep the limits separate.
The source build in 316507 supplies the original density routine.
Refresh Q before each submission. Repeat the last command for
`MASS_GRID=1000000` and `MASS_GRID=10000000`. The original rate
parameter is divided by four. The `988` control uses 988.19.

```bash
rev=05504b516fdcca9b01a89c4268f24fd2f510334f
qsub -q "$Q" -v REVISION="$rev",PLANE_SAMPLES=1 rust/pbs/physics_controls.pbs
sample=03c45cf4d9380a985bb42b89fb9fca8b33b77ea5
qsub -q "$Q" -v REVISION="$sample" rust/pbs/planar_mass_rates.pbs
grid=511b58ba3ca4cdeeb741b10102c2e7d7254cc82b
qsub -q "$Q" -v REVISION="$grid",MASS_GRID=988 rust/pbs/planar_mass_rates.pbs
```

Use these lightweight checks for the stored probability tables. The
PBS command rereads the original density calculations on Kodiak.

```bash
python3 -B rust/reports/9hq/check.py
python3 -B rust/reports/9hr/check.py
python3 -B rust/reports/9hq/test_completion.py
qsub -q "$Q" -v REVISION="$(git rev-parse HEAD)",STAGES=9hq+9hr rust/pbs/archive_checks.pbs
```

The original 318478 job stopped at the four-hour limit. PBS reported
−29 even though the final line of its log claimed success (#245).
The [220 preserved rows](reports/9hq/progress.tsv) are indexed by
radius in the comparison. The 132 missing values remain explicit.
The six completion tests exercise the current driver's shell status
without rerunning a long integration. For future continuation of these
rows use the same original calculation revision, RATE=10000000 and
PRIOR_JOB=318478.bcm11 only after maintenance, if the original directory
is available. Check all three manifest entries before reusing any rows.

### Final overnight manifest

Check the [planned scripts and variables](reports/9ga/controls/final_plan.tsv)
before submission using `python3 -B rust/reports/9ga/candidate.py`.
Resolve `@candidate` to the pinned full commit and each other `@name`
to the successful same-round PBS ID with its `.bcm11` suffix. Keep the
literal historical IDs for reference data. Use the time limit in
the third column, including the two 45-minute parallel jobs.
The [57 controls](reports/9ga/controls/final.tsv) retain all columns and
9,760 data rows from successful targeted comparisons. They include the
corrected compartment displacement. The earlier [31 controls](reports/9ga/controls/extended.tsv)
preserve the original difference. Keep the [1–64 thread check](#pinned-thread-sweep)
on the same revision and retain its three receipts separately.

### Priority evidence

The [second review](reports/9gs/README.md) covers 9gb. The
[final review](reports/9gc/README.md) covers 9gc and has its own
[Git-only instructions](#final-candidate-replay). The
[current index](PRIORITIES.tsv) maps each priority to the actual solver
and driver, PBS ID, queue, exit code, source manifest and result. Run
these lightweight checks in the full Git checkout, from its root.

```bash
python3 -B rust/tools/test_priority_evidence.py
python3 -B rust/tools/feature_matrix.py --check
python3 -B rust/reports/9gs/hybrid.py 9gb
```

To update the two [feature](tools/features.txt) and [priority](tools/priorities.txt)
lists, review the original decisions first. Set `ROUND` in
[feature_matrix.py](tools/feature_matrix.py) to the reviewed round only
when all inputs have been recorded. Run the generator without `--check`
and review both TSV files and the Markdown diff. The index checks the
common solver, parent IDs for supplemental runs, source jobs and file
names in raw_tables, the nine protocols
and the original interval decisions. It deliberately retains the failed
planar interval. A change in verdict requires reviewing the evidence and
updating the stated result.

**P3.** The [restart chain](reports/9gb/chains/queue.tsv) needs the
successful Rayon and 64-thread jobs from the same round. Each of the
two models uses one serial baseline and two independent chains changing
the worker count eight times per chain, with serial at the end.
Each output becomes the next input. The final native state must also
match the uninterrupted serial run. Recheck the queue before submitting
each of the following jobs. For new runs replace the two parent IDs with
the corresponding new ones and use the solver and driver from the frozen
candidate.

```bash
rev=e3ef77584b45738c9e1bd97c50298064e72bfbf0
driver=55adcd8e7c96df9fe6f899b5dc79b099333e1951
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",RAYON_JOB=318623.bcm11,THREAD_JOB=318848.bcm11 rust/pbs/thread_chain.pbs
```

**P6.** Use the same solver throughout the
[three hybrid jobs](reports/9gb/hybrid/queue.tsv). For a new round
set both driver variables to that candidate. The two children reuse
the parent's executables, serial controls and checkpoints. Wait for
exit 0 from the parent, substituting its current job ID for the
historical one below. Request one host for the four-core timings and
two distinct hosts for the cross-node restart. Compare the actual
per-rank CPU sets recorded by the launch wrapper.

```bash
rev=e3ef77584b45738c9e1bd97c50298064e72bfbf0
parent=3d540910db095eb44c1f049e04281e61fe3da4e6
child=d47b2eac5981b82b5b9601d20624213f00472ecb
qsub -q "$Q" -v REVISION="$rev",DRIVER="$parent" rust/pbs/hybrid.pbs
```

```bash
base=318942.bcm11
qsub -q "$Q" -v REVISION="$rev",DRIVER="$child",HYBRID_JOB="$base" rust/pbs/hybrid_nodes.pbs
qsub -q "$Q" -v REVISION="$rev",DRIVER="$child",HYBRID_JOB="$base" rust/pbs/hybrid_scale.pbs
```

For new evidence, write `hybrid/queue.tsv` and the matched terminal
`hybrid/receipts.tsv` in the format above. Then use
`python3 -B rust/reports/9gs/hybrid.py 9gc --capture target/pbs` once
to import the output. Omit `--capture` to review saved results.

**P7–P11.** Run the full replay through PBS. The command below repeats
318947 with Git data alone, including the P6 checks. The revision is
the archive commit. It includes the original solver ID in the recorded
job variables and the archived build log. For a new round change
`STAGE` and use a commit containing the raw archive, thread and hybrid
evidence, and both nodes' processor and allocation records.

```bash
archive=4bc819fd154f26bf81dc725367f0455d62bd7095
qsub -q "$Q" -v REVISION="$archive",STAGE=9gb rust/pbs/priority_checks.pbs
```

For the first replay of a new round set `CAPTURE=1` as an additional
PBS variable to compare the scaling job's original hardware and log
with the archive. Save the resulting `ensembles.tsv` in the round's
`review` directory and commit it. Repeat with that commit and without
`CAPTURE` to verify the record independently. Record both IDs and
logs as in [9gb](reports/9gb/review/queue.tsv). The interval comparison
uses the same draws across layouts. It preserves the original 27/28
and the independent 21/21 result.

### Recovering inputs and commands

Use the [historical input map](reports/9gt/inputs.tsv) and the
[producer guide](reports/9gt/README.md) to distinguish older references
from the 14 dependencies in [the main plan](reports/9ga/controls/final_plan.tsv).
The [seven supplemental runs](reports/9ga/controls/final_supplement.tsv)
have seven further links to a successful job in this round.
The [command printer](tools/regression_command.py) never submits work.
Choose a queue after comparing all five, assign its name to Q, and set
rev to the full solver commit to test. These examples only print commands.

```bash
python3 -B rust/tools/test_regression_command.py
rev=$(git rev-parse HEAD)
python3 -B rust/tools/regression_command.py serial_ci --queue "$Q" --candidate "$rev"
python3 -B rust/tools/regression_command.py domain_planes --queue "$Q" --candidate "$rev"
```

Use a new parent ID for each dependency. For instance, once the
package from that revision finishes, set PACKAGE_JOB to the PBS ID
including the `.bcm11` suffix. Before launching the downstream job,
wait for the continuation and set LONG_JOB to its successful ID.

```bash
python3 -B rust/tools/regression_command.py continuation --queue "$Q" --candidate "$rev" --input SERIAL_PACKAGE="$PACKAGE_JOB"
python3 -B rust/tools/regression_command.py downstream --queue "$Q" --candidate "$rev" --input LONG_JOB="$LONG_JOB"
```

A literal older job such as REFERENCE_JOB stays fixed unless replaced
explicitly via `--input`. For contact_states_forms the two optional keys
SPHERE_BUILD and SPHERE_MAIN replace the historical defaults.
Check every dependency's original solver, files and terminal status.
The command printer checks arguments only. Once 9gc has all 272
solver receipts, use `python3 -B rust/tools/regression_command.py --check-recorded`
to verify the actual variables, resource limits and parent IDs. The
command check excludes later data collection and verification jobs.

To repeat 318956 using Git alone, and look up the original surface
diagnostic without finding its old job folder, use the commands below.
The first is a PBS replay. The second reads only one small archived log.

```bash
archive=ab60d88f95c3977b3bcd6f0f22045d542d122cc9
qsub -q "$Q" -v REVISION="$archive" rust/pbs/input_records.pbs
python3 -B rust/reports/9gt/inputs.py --show 317661 job.log | tail -n 5
```

If the 9cv directories are unavailable but the round under review
still has its original files on Kodiak, restore those baseline tables
in the collector's temporary directory. For a new round use a driver
commit containing its queue and receipts. The following reproduces
318957 with the 9gb inputs. Compare the result only after exit 0.

```bash
driver=bd379b005382ff86fd9037db5bbd7b6d2c6a551d
audit=$(qsub -q "$Q" -l walltime=00:12:00 -v DRIVER="$driver",STAGE=9gb,DETAIL=1,BASELINE_ARCHIVE=1 rust/pbs/overnight.pbs)
qstat -xf "$audit"
```

```bash
cmp rust/reports/9gt/restored-results.sha256 "target/pbs/$audit/results/evidence.sha256"
```

If the recent run directories are also gone, follow the
[Git-only priority checks](#priority-evidence) instead. The original
tables, logs, available manifests and decisions remain reviewable.
The historical archives omit executables and per-step scratch files.

### Full table comparison

[9gu](reports/9gu/README.md) records the historical producers of the
planned 265 outcomes and 376 tables. The first commands below run
small checks on committed metadata. The PBS job repeats 318961 by
reading the prior raw directories. It uses the original log exits
and leaves all prior PBS receipts unchanged.

```bash
python3 -B rust/reports/9gu/test_compare.py
python3 -B rust/reports/9gu/compare.py
controls=b76d8ddb7674120141ddf61cc7532b61f31369ca
qsub -q "$Q" -v REVISION="$controls" rust/pbs/round_controls.pbs
```

Once the new round is archived, review the actual scheduler and shell
status, counts, table inventory and content for each test. The following
two commands read the saved metadata and the six small timing tables.
The [priority replay](#priority-evidence) also reads the entire raw ZIP
on PBS to verify the original bytes and recalculates the intervals.

```bash
python3 -B rust/tools/regression_command.py --check-recorded
python3 -B rust/reports/9gu/compare.py 9gc
```

For 9gc the last command must still report exactly three changed tables
and exit 1. Compare the [original output](reports/9gc/offset/strict.txt)
and run the [separate review](reports/9gc/offset/README.md).
The twelve reference differences remain recorded as exit 1 even when
they reproduce exactly. For any changed file, locate its expected source
in [tables.tsv](reports/9gu/tables.tsv), then inspect the new job with
`python3 -B rust/reports/9ga/pack.py 9gc --show TEST FILE`. Keep the old
and new results and document the cause before updating an acceptance
decision.

### Interrupted regression jobs

The [9gc interruption record](reports/9gc/attempts/README.md) retains
the original PBS receipts for [#246](https://github.com/LifeWorks/GROOVE/issues/246)
and [#247](https://github.com/LifeWorks/GROOVE/issues/247).
The [missing output](reports/9gc/absent/README.md) for 319217 was
discovered during collection. The final replay verifies this additional
pair (#248, 319217 to 319302) alongside the 41 interrupted attempts.
The [mapping](reports/9gc/attempts/replacements.tsv) links each to a new
job with the same inputs. Keep the original decisions for completed
comparisons, including failures. Inspect the terminal state, exact log
message and missing outputs before deciding whether a run was interrupted.

The following checks apply to the completed round. The first command
checks the small records, including examples of changed scripts, inputs,
core counts, time limits and missing queue observations. The PBS job
also reads back the interrupted files, compares their contents to the
index, and verifies that each interruption is linked to a distinct
new job. It needs only the Git checkout. Choose `Q` from the eligible
queues after checking current capacity and waiting jobs.

```bash
python3 -B rust/reports/9gc/attempts/test_attempts.py
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av
proof=$(git rev-parse HEAD)
qsub -q "${Q:?select an available queue}" -v REVISION="$proof",VERIFY=1 rust/pbs/interrupted.pbs
```

To inspect a single file from an interrupted job, follow the
[example for 318998](reports/9gc/attempts/README.md). The main
[overnight evidence](#offline-overnight-evidence) includes each
comparison once. The additional attempts have a separate archive.
Keep its receipts separate when counting tests.

### Rebuilding the plane inputs

[319284](reports/9hq/recovery/prepare.log.txt) tested recovery of the
two original integration objects, rate, input grid and partial progress
from Git. The rehearsal uses only the three revisions in the log. No
prior `target/pbs` paths are required. The original 318478 result remains
220 rows of 352 with PBS status −29. The following lightweight comparisons
work in the repository even if its PBS directories have been removed.

```bash
(cd rust/reports/9hq && sha256sum --quiet -c tables.sha256)
(cd rust/reports/9hq/recovery && sha256sum --quiet -c evidence.sha256)
git cat-file -e 8159fc90acb159941f596a2b47c04492925f24e6^{commit}
git cat-file -e 8cb8205912e81cf8db6cc6a3fd887e3af8d7b285^{commit}
cmp rust/reports/9hq/{reference,recovery/prepare}.sha256
python3 -B rust/reports/9hq/check.py
```

After maintenance, if inputs need rebuilding, refresh queue availability
and set `Q` before submitting the five-minute preparation job. Record
its new ID. This job builds the reference routines with the original
flags, checks their hashes and links the archived driver. It stops
before the first integration.

```bash
rev=e4f71b4221c447bfd8e2cd18dc523e897a785488
qsub -q "${Q:?select an available queue}" -v REVISION="$rev" rust/pbs/plane_inputs.pbs
```

Use the returned job ID in place of `319284.bcm11` when checking a
fresh preparation. Wait for PBS state F and exit 0 before using it.

```bash
prep=319284.bcm11
qstat -xf "$prep"
work="target/pbs/$prep"
tail -n 4 "$work/job.log"
cmp "$work/manifest.sha256" rust/reports/9hq/reference.sha256
cmp "$work/progress.tsv" rust/reports/9hq/progress.tsv
cmp "$work/objects.sha256" rust/reports/9hq/recovery/prepare-objects.sha256
(cd "$work/reference/obj/reactions" && sha256sum -c ../../../objects.sha256)
```

For a later continuation use `prior=318478.bcm11` when the original
directory still matches, or the verified `prep` ID if it is missing.
Use the original `RATE=10000000` and `REVISION=8cb8205912e81cf8db6cc6a3fd887e3af8d7b285`,
with `PRIOR_JOB="$prior"`. The input check in
[plane_rows.pbs](pbs/plane_rows.pbs) requires exactly these two objects.
Follow the [continuation instructions](#resuming-the-high-rate-reference)
for either original or recovered objects. This
partial recovery covers the integral routine only. For the complete
serial executable see [historical inputs](reports/9gt/README.md).

### Final candidate replay

[9gc](reports/9gc/README.md) froze the solver and test drivers at
`a83097922c79c07b24170c99dc6419d4c9f94691`. Use a full Git checkout
of `rust-rewrite` with the later evidence commits. Run Python without
optimization so the assertions run. These lightweight checks work even
when the old PBS directories have been removed.

```bash
python3 -B rust/tools/feature_matrix.py --check
python3 -B -m unittest discover -s rust/tools
python3 -B rust/tools/regression_command.py --check-recorded
python3 -B rust/tools/check_scheduling.py 9gc
python3 -B rust/reports/9gu/test_compare.py
python3 -B rust/reports/9gc/offset/release_review.py
python3 -B rust/reports/9gc/offset/test_review.py
python3 -B rust/reports/9gc/attempts/test_attempts.py
python3 -B rust/reports/9hq/test_completion.py
(cd rust/reports/9gc/review && sha256sum --quiet -c evidence.sha256)
(cd rust/reports/9gc/archive && sha256sum --quiet -c evidence.sha256)
```

The [strict comparison](#full-table-comparison) still exits 1 on 9gc.
`release_review.py` requires its exact output and the [three historical
pairs](reports/9gc/offset/README.md) across the #237 fix. It checks
the before and after files against both sets of saved digests. The
coordinate and associated verdict changes must be the eight recorded
rows. A successful replay preserves all 12 original nonzero exits
and the failed interval for #208.

After maintenance, use PBS for the full archives. Choose the available
queue `Q` independently for each submission. The first repeats 319315
with Git alone, the second repeats 319313. Leave `CAPTURE` unset.
Both write to new directories and need no original solver runs.

```bash
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av
proof=$(git rev-parse HEAD)
review=$(qsub -q "${Q:?select an available queue}" -v REVISION="$proof",STAGE=9gc rust/pbs/priority_checks.pbs)
printf '%s\n' "$review"
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av
attempts=$(qsub -q "${Q:?select an available queue}" -v REVISION="$proof",VERIFY=1 rust/pbs/interrupted.pbs)
printf '%s\n' "$attempts"
```

Record both IDs. After both jobs finish, compare their receipts and logs
to [319315](reports/9gc/review/verify.log.txt) and
[319313](reports/9gc/archive/verify_attempts.log.txt).

```bash
for job in "$review" "$attempts"
do
    qstat -xf "$job" | grep -E 'job_state|Exit_status|resources_used.walltime'
    tail -n 8 "target/pbs/$job/job.log"
    test "$(tail -n 1 "target/pbs/$job/job.log")" = 'exit=0' || break
done
```

Expect F and exit 0 for both jobs. The first log contains the original
strict exit 1 before the final exit 0. It checks 903 files, 376 tables,
185/186 intervals, 272 job commands and 1,360 queue observations. The
interruption review checks 42 pairs including 319217 and 319302.
Each job manifest refers to its own `REVISION`. Later documentation
commits can change its file list.

To repeat one of the six historical comparisons, check [input
availability](#recovering-inputs-and-commands) and the [offset job
manifest](reports/9gc/offset/queue.tsv). For example, to repeat 319303
with the original executable, use the following commands after
selecting an available queue.

```bash
driver=a83097922c79c07b24170c99dc6419d4c9f94691
git diff --exit-code "$driver" -- rust/pbs/site_switch.pbs &&
test -x target/pbs/316507.bcm11/cpp &&
qsub -q "${Q:?select an available queue}" -v REVISION=ba2eccee31ee90d0bb25162891cff50b035375de,DRIVER="$driver",REFERENCE_JOB=316507.bcm11,SUITE=concurrent rust/pbs/site_switch.pbs
```

Compare the resulting `concurrent.tsv` with the
[saved table](reports/9gc/offset/before_concurrent.tsv).
Keep original and repeat receipts separate.

### Maintenance checkout rehearsal

[319317](reports/9gc/recovery/README.md) checked all three rounds and
the eighteen 9ha through 9hr reports in a separate, local Git clone.
It restored 64 older tables and used no previous job directory.
For a repeat after maintenance use the recorded evidence commit and
a current choice of queue. The script compares the frozen source and
tests to that commit. Later development can continue on the branch.

```bash
proof=4ce005138506549eaa9eddeec9789c7c4fae8b3b
git merge-base --is-ancestor "$proof" refs/heads/rust-rewrite
(cd rust/reports/9gc/recovery && sha256sum --quiet -c evidence.sha256)
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av
git diff --exit-code "$proof" -- rust/pbs/maintenance_replay.pbs &&
job=$(qsub -q "${Q:?select an available queue}" -v REVISION="$proof" rust/pbs/maintenance_replay.pbs)
printf '%s\n' "$job"
```

Check for PBS state F and exit 0. Compare both input lists against
the ones produced in the copied checkout and inspect the end of the log.

```bash
qstat -xf "$job" | grep -E 'job_state|Exit_status|resources_used.walltime'
run="target/pbs/$job"
cmp "$run/trees.txt" rust/reports/9gc/recovery/trees.txt
cmp "$run/inputs.sha256" rust/reports/9gc/recovery/inputs.sha256
tail -n 5 "$run/job.log"
```

Use the [shorter 9gc replay](#final-candidate-replay) if only the final
comparison needs verification. Use [the input rebuild](#rebuilding-the-plane-inputs)
to prepare the two reference objects needed to resume #222.

### Resuming the high rate reference

The first post-maintenance continuation under #222 started with 132
unreturned radii at k = 2,500,000. For the next continuation see
[the 320-row prefix](#continuing-the-320-row-prefix). The original
driver takes `RATE=10000000` and divides by four. Check the current
queue before submitting a 32-core, four-hour job. The separate
k = 250,000 comparison has four returned values. It is a different
input and cannot reuse these rows. Completing the grid alone leaves
the original high-rate end-to-end trajectories open.

From the repository root, set `prior=318478.bcm11` if that original
directory and the two objects in 316507 are present. Otherwise set
`prior=319284.bcm11` if the verified preparation survives, or set
`prior` to the full ID returned by [rebuilding the inputs](#rebuilding-the-plane-inputs).
Use the same Bash session for the commands below. Run the input checks
first. The wrapper from 6d68039 handles incomplete termination (#245).
The original revision 8cb8205 supplies the archived source and manifest.
For a prepared input, only the path to the reference copy changes in
a new temporary submission script.

```bash
set -e
driver=8cb8205912e81cf8db6cc6a3fd887e3af8d7b285
wrapper=6d68039820bc5bb20e32a114f361c3727be2758a
prepared="target/pbs/${prior:?set prior to the original or a verified preparation ID}"
case "$prior" in
    318478.bcm11) reference=target/pbs/316507.bcm11/reference ;;
    *) reference="$prepared/reference" ;;
esac
grep -Fx "Input rate 10000000" "$prepared/job.log"
cmp "$prepared/manifest.sha256" rust/reports/9hq/reference.sha256
cmp "$prepared/progress.tsv" rust/reports/9hq/progress.tsv
objects="$PWD/rust/reports/9hq/recovery/prepare-objects.sha256"
(cd "$reference/obj/reactions" && sha256sum -c "$objects")
test -d "$reference/include"
git cat-file -e "$driver^{commit}"
work=$(mktemp -d "$PWD/target/plane-resume.XXXXXXXX")
git show "$wrapper:rust/pbs/plane_rows.pbs" > "$work/plane_rows.pbs"
script="$work/plane_rows.pbs"
if test "$prior" != 318478.bcm11
then
    grep -Fx 'ref="$root/316507.bcm11/reference"' "$script"
    sed 's|^ref=".*"$|ref="$root/$PRIOR_JOB/reference"|' "$script" > "$work/from_git.pbs"
    script="$work/from_git.pbs"
    grep -Fx 'ref="$root/$PRIOR_JOB/reference"' "$script"
fi
bash -n "$script"
sha256sum "$script"
```

Both paths were checked using 318478 and 319284. For the original
objects the resulting script digest is
`cb5976493f4e55d0e355e90d614fd130c67ccb473778988eada0b0788b1dda53`.
For the prepared objects it is
`9a234f0e6a736023f0a2afec2fcfc0d28cc1fd9eee0abdb2b9961231183031e0`.
Neither input check performs an integration. Check for an already
running continuation and select `Q` by available resources and backlog.

```bash
qstat -u fengs
qstat -Q maggard craven capybara kevlishvili zeke
pbsnodes -av
job=$(qsub -q "${Q:?choose an available queue with 32 cores}" -v REVISION="$driver",RATE=10000000,PRIOR_JOB="$prior" "$script")
printf '%s\n' "$job"
```

Record the new job ID, parameters and wrapper digest. Wait for a
terminal state. Save the PBS receipt even if the driver was interrupted.
For a complete job expect F, exit 0, 352 distinct rows and a verified
`rows.sha256`. Record a partial run as incomplete and preserve its
progress. The comparison below takes the original rows as a prefix
and writes to a new file. It was checked against both initial copies
and regenerated [the same baseline](reports/9hq/comparison.tsv).

```bash
result="target/pbs/$job"
qstat -xf "$job" | grep -E 'job_state|Exit_status|resources_used.walltime'
tail -n 6 "$result/job.log"
wc -l "$result/progress.tsv"
cmp "$result/manifest.sha256" rust/reports/9hq/reference.sha256
if test -f "$result/rows.sha256"
then
    (cd "$result" && sha256sum -c rows.sha256)
fi
python3 -B - "$result" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0, "rust/reports/9hq")
import check
job = Path(sys.argv[1])
p = job/"progress.tsv"
assert p.read_bytes().startswith((check.here/"progress.tsv").read_bytes())
table = check.compare(check.here/"plane-grid.tsv", p)
with (job/"comparison-9hq.tsv").open("x") as out:
    out.write(table)
PY
```

The original comparison expects the four known moderate-rate failures
and flags any new discrepancy. Investigate additional differences
before changing any expected result. Keep each partial progress file,
the scheduler verdict, the new comparison and logs in a separate report.
A second interruption needs its latest progress as input for the next
run. Preserve [9hq](reports/9hq/README.md) as the original 220-row record.

### Continuing the 320-row prefix

335805 completed the final 32 rows. [336381 and 336382](reports/9hs/README.md)
checked the full chain against direct and archived data. Reproduce the
completed result using the second command below with an available queue.

```sh
python3 -B rust/reports/9hs/check.py
qsub -q "$QUEUE" -v REVISION=c24f88e1c905fd5f8f3fcb9249f0aaa1c0cb0db3,GIT_ONLY=1 rust/pbs/plane_resume_review.pbs
```

The following steps describe the original capture. 335805 started
with the 320 rows confirmed by 335804. Keep each partial job under a unique
name. After PBS state F, record the receipt and compare the prefix
before saving results. Use the actual job ID if repeating this step.

```bash
qstat -xf 335805.bcm11
folder=rust/reports/9hs
result=target/pbs/335805.bcm11
cmp "$result/manifest.sha256" "$folder/330296-manifest.sha256"
head -n 320 "$result/progress.tsv" | cmp - "$folder/330296-progress.tsv"
wc -l "$result/progress.tsv"
tail -n 6 "$result/job.log"
python3 -B rust/tools/pbs_receipts.py "$folder/queue.tsv" --previous "$folder/receipts.tsv" >"$folder/new.tsv" &&
    mv "$folder/new.tsv" "$folder/receipts.tsv"
cp "$result/progress.tsv" "$folder/335805-progress.tsv"
cp "$result/manifest.sha256" "$folder/335805-manifest.sha256"
cp "$result/job.log" "$folder/335805.log.txt"
if test -f "$result/rows.sha256"
then
    (cd "$result" && sha256sum -c rows.sha256) && cp "$result"/rows_*.tsv "$folder/335805-rows.tsv"
fi
```

Commit the finished evidence. Submit `rust/pbs/plane_resume_review.pbs`
with `REVISION` set to that commit. Use its output to update
`chain.tsv` and `comparison.tsv` only after all prefix checks pass.
For a Git-only replay use a commit including those tables and
`GIT_ONLY=1`. If additional integration is needed, take the last
confirmed job as `PRIOR_JOB`, preserve `RATE=10000000` and the
source and wrapper revisions above. Should the original job
directories be unavailable, [rebuild the inputs](#rebuilding-the-plane-inputs).
Use a fresh preparation directory, retaining the original job data.
Replace its prepared 220-row progress copy with the latest archived
progress after checking the shared prefix, then use the prepared
objects path above. Preserve the preparation ID alongside the
logical predecessor for that review.

### Shared release

[9ht](reports/9ht/README.md) holds the rigid partner comparison.
Select the least loaded eligible queue for each submission using
`qstat -Q maggard craven capybara kevlishvili zeke` and `pbsnodes -av`.
From the repository root set Q to that queue, then submit the comparison.

```bash
rev=a64c842f6d5e6be1a7eaf3185fff6ffe72d5d7c2
driver=ed2daed1d39dcd187262d72b412c44a746d0b9c3
job=$(qsub -q "${Q:?select an available queue}" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=shared_release rust/pbs/site_switch.pbs)
printf '%s\n' "$job"
```

After a terminal PBS exit 0, require the last line of
`target/pbs/$job/job.log` to read `exit=0`. Compare
`cmp rust/reports/9ht/shared_release.tsv "target/pbs/$job/shared_release.tsv"`.
The control also runs under `rust/pbs/serial_ci.pbs` and
`rust/pbs/functional.pbs` as two Rust tests in `coupled/assembly_counts.rs`.
Only those jobs use `-v REVISION="$rev"` alone.

### Shared point actions

Select Q afresh using the [queue procedure](#queue-selection) before
each submission. Use the full hashes below for the original comparisons.
Keep the original drivers when replaying a newer solver.

```bash
rev=a15a59b3dd181f906ee0c2d16643a121a82d4ba9
driver=0307359e4a965dbc5ac06a843b1879a8062bba4c
job=$(qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=shared_points rust/pbs/site_switch.pbs)
printf '%s\n' "$job"
```

After PBS finishes, verify the receipt and the final line of the job log.
Compare both `shared_points.tsv` and `gates.tsv` against [9hw](reports/9hw/README.md).
The strict decision remains a failure at 120 of 192. The 36 unavailable
C++ trajectories are identified in [9hu](reports/9hu/terminal.tsv).
All available trajectories and both 192-case Rust checks must pass.

For the deterministic workers, set `shape=box` and repeat with
`shape=sphere`. Use the same two geometries with `sphere=0` or
`sphere=1` respectively for distributed reactions.

```bash
rev=e9ecf9eb6658d4648b36115aed9b66e9de94560c
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$rev",POINT_SET="shared_${shape:?}" rust/pbs/point_workers.pbs
```

```bash
rev=f5a504b178951c1641a689be6938c583d2a4f82d
driver=74e4c044e8a4c3d2a707145876846a23f630dbcb
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=5,SPHERE="${sphere:?}" rust/pbs/domain_coupled.pbs
```

Check `workers.tsv` under the new job ID for 294 segments and
`partners.tsv` for 128. Compare the latter with `rust/reports/9hv/$shape.tsv`.
The worker test also verifies the 4-rank and 2-rank rotation and free
deletion counts in `population_edits`. Keep these counts separate from
later catalytic removals.

### Adding point partners

Run these commands from the repository root. Choose a queue `Q` from
the current five-queue and node readings before each submission.
Use `shape=box` and `sphere=0`, then `shape=sphere` and `sphere=1`.
For the first job use `grid=wide`, then `grid=slow`. To reproduce the
original small domain, omit `,GRID_CASE="${grid:?}"` and use the driver
`b8d28591e47686dd8a6da7fa65ca64928e02e237`. Keep the incomplete
C++ returns in the [9hy table](reports/9hy/summary.tsv).

```bash
rev=b983f40e8fab3870d9665649329e49206c06df9e
driver=57a68d19625216449aba8fcbf41b7b6d0fd0296d
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=partner_add,BODY_VOLUME="${shape:?}",GRID_CASE="${grid:?}" rust/pbs/site_switch.pbs
```

Run the next command with `action=change` and `action=remove` for
each geometry. This driver includes both corrections to the
[9hz](reports/9hz/README.md) verifier. For an existing job, add
`,SOURCE_JOB="${saved:?}"` to the variables using its full PBS ID and
substitute `rust/pbs/partner_recheck.pbs`. That path reads the original
outputs and compares successful earlier checks. Expect 224 data rows
in `target/pbs/$job/added.tsv`.

```bash
driver=a2b876f11ebbc9fc35a85cf759951bfde49b4356
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=6,SPHERE="${sphere:?}",ACTION="${action:?}" rust/pbs/domain_coupled.pbs
```

For [9ia](reports/9ia/README.md) the two actions run together,
832 data rows in `workers.tsv` per job.

```bash
driver=a727d44b2b89c15b1b309a07b19995075f86d486
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",POINT_SET="added_${shape:?}" rust/pbs/point_workers.pbs
```

Verify the archived results without a simulation.

```bash
python3 -B rust/reports/9hy/check.py | diff -u rust/reports/9hy/summary.tsv -
python3 -B rust/reports/9ia/check.py | diff -u rust/reports/9ia/summary.tsv -
```

### Planar point actions

Choose `Q` from the current resources for each job. Run once with
`group=mixed` for 32 cases and again with `group=flat` for 16 cases.
Use the same serial reference. See [9ib](reports/9ib/README.md)
for the first-step and later-capture controls.

```bash
rev=66569f06a15614d47261d28f0eeb6bbee1ec0abe
driver=e4c1cffbeae713cc6c1b37259716911e271018ea
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB=316507.bcm11,PLANE_SET="${group:?}" rust/pbs/planar_actions.pbs
```

Compare `target/pbs/$job/planar_actions.tsv` with the archived
`rust/reports/9ib/$group.tsv`. Check both C++ exits, all ten
comparison fields and the native continuation hash on each row.

### Distributed planar state changes

Choose a live queue for each job. Use `planar=A`, `planar=B` and
`planar=AB` for [9ic](reports/9ic/README.md). Each run produces
128 rows apiece in `catalytic.tsv` and `plane.tsv`, excluding the
headers. Match them against the lower-case type name with extensions
`.tsv` and `_plane.tsv` under `rust/reports/9ic/`.

```bash
rev=11786abfa2008585e98c8fb5e8cd3e62a95179a9
driver=66ec5145d15f4be9ec9c6252ff8a8627a3f091df
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",CONTINUATION=7,PLANAR_TYPES="${planar:?}" rust/pbs/domain_coupled.pbs
```

### Point deletion with state changes

The [unit test](reports/9id/README.md) and
[serial comparison](reports/9ie/README.md) use the same slot convention.
Use a newly selected queue for each submission. The comparison deliberately
retains the strict XYZ header check. Inspect all 72 rows in `joint.tsv`
even when that check exits 1.

```bash
rev=0607f3d1c09adcb19037ba2bc175e3fd1b7fb53f
driver=44a24bc6cb63b8f62aff98593cd9cd525ea50137
qsub -q "${Q:?}" -v REVISION="$rev",DRIVER="$driver",REFERENCE_JOB=316507.bcm11,SUITE=joint_actions rust/pbs/site_switch.pbs
python3 -B rust/reports/9ie/check.py | diff -u rust/reports/9ie/summary.tsv -
```

For the original comparison use `6c51b75c3a5b0c92c807eaac42203fd0f48985a0`.
For the corrected unit tests use `e61ad45db0dd3d621b19380eaa880c348b83769d`
as `REVISION` with `rust/pbs/serial_ci.pbs` and `rust/pbs/functional.pbs`.

### Reactive strong and weak scaling

Read the [timing protocol](reports/9if/protocol.md) first. Choose a
queue `Q` with two free four-core nodes. The default domain scaling
driver still tests free motion. Set `SCALE_REACTIONS=1` for the
reversible pair series. All builds and measured launches run in PBS.

```bash
rev=5fc01b9e9e6fd4eb9316c792bea24ea189398004
qsub -q "${Q:?}" -v REVISION="$rev",SCALE_REACTIONS=1 rust/pbs/domain_scale.pbs
python3 -B rust/reports/9if/check.py | diff -u rust/reports/9if/summary.tsv -
```

The second command verifies the archived results. In a new run compare
the per-N event and frame hashes, collect `steps.tsv`, `timings.tsv`,
the hardware, placement and binding files, and each rank's five
`collective_profile` rows from `$name-logs/1/rank.$rank/stderr`.
Use a new report directory. The elapsed times depend on placement
and other work on the hosts.

### Distributed rigid contact regions

The first two [9ih controls](reports/9ih/README.md) use the in-process
transport on compute nodes. Run the following after checking current
queue load. Each script archives its revision into a fresh PBS directory.

```bash
qsub -q "$QUEUE" -v REVISION=36a97c6d23ba8e8bd15c2d7e7479e35be4f21394 rust/pbs/serial_ci.pbs
qsub -q "$QUEUE" -v REVISION=6e55aada58b08ab109a54ac591ac147f98210032 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION=5f48a0f649ca2f1ad75e7a2c813b8606e284f1a5 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION=a17acaefb877bdfb19b47543b4c01b38f060b382 rust/pbs/serial_ci.pbs
qsub -q "$QUEUE" -v REVISION=d50e955791f012d24e3364754f2b1a1873e192f8 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION=a08cb305fbba93aedda2038f328b9603519fa70a,DRIVER=8238f12deb5477432e89441d2fb292993d2f95cb rust/pbs/domain_assemblies.pbs
```

See [9ii](reports/9ii/README.md) for the real MPI controls. Compare the
pose, event, count, histogram, observable and final CIF digests on one
and four ranks. Verify the resumed trajectories against the uninterrupted
run and keep the transition snapshots at all common times.

For the post-maintenance [common round](reports/9ig/protocol.md), run
`python3 -B rust/reports/9ig/review.py --ledger --partial` on the current
ledger. Commit the receipt snapshot before a compute-node comparison.
Use `qsub -q "$QUEUE" -v REVISION=$(git rev-parse HEAD),PARTIAL=1 rust/pbs/common_review.pbs`
for interim reports. Omit `PARTIAL` for the final archive after all 297
producers finish. Check changes in `decisions.tsv` and `comparison.tsv`.
The expected nonzero exits remain failures in the scientific record.

### December 24 replays

Use the current least loaded eligible queue for each submission. The
[archived round](reports/9ig/README.md) can be replayed entirely from
Git. Run the ledger and small summary checks from the repository root.

```bash
python3 -B rust/reports/9ig/review.py --ledger
python3 -B rust/reports/9im/check.py | diff -u rust/reports/9im/summary.tsv -
qsub -q "$QUEUE" -v REVISION=878b9b6a052f271083574702cd67fc4953ba3e3a rust/pbs/round_replay.pbs
qsub -q "$QUEUE" -v REVISION=7f63454d179d6a2460d19da40ee29b341c92387f rust/pbs/domain_rigid.pbs
qsub -q "$QUEUE" -v REVISION=37181de9f3e85d0bf62512dc26b91c4c12303f91,DRIVER=05b9939cd86c587d14cba91a17ea40db72b78195,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=independent_return rust/pbs/site_switch.pbs
```

The last command uses the two reference builds listed in
[9im](reports/9im/queue.tsv). For two-node scaling and a replay of
the original rank profiles use the following submissions. The final
command reads the original 335351 and 335369 folders and
the two-region samples. Keep measurements from new allocations separate.

```bash
qsub -q "$QUEUE" -v REVISION=900e6629894e0a89b86adbc83ca8b2d3c8f81868 rust/pbs/domain_scale.pbs
qsub -q "$QUEUE" -v REVISION=900e6629894e0a89b86adbc83ca8b2d3c8f81868,SCALE_REACTIONS=1 rust/pbs/domain_scale.pbs
qsub -q "$QUEUE" -v REVISION=ad5f93df7bd98e643f1fab42f1785fa1694608c5 rust/pbs/rigid_review.pbs
```

Replay [9in](reports/9in/README.md) with
`python3 -B rust/reports/9in/check.py | diff -u rust/reports/9in/summary.tsv -`.
For a fresh run, choose each of the eight `corrected_` model rows
from the [submission table](reports/9in/queue.tsv) and recheck the
live queue before submitting it. For example, to test both types
on a plane use the following command.

```bash
qsub -q "$QUEUE" -v REVISION=92ed8a131d8a6f24e242b8978cc7f383105383e5,CONTINUATION=7,PLANAR_TYPES=AB rust/pbs/domain_coupled.pbs
```

The independent reverse reactions and replayed rigid regions have
separate [point](reports/9io/README.md) and [rigid](reports/9ip/README.md)
checks. The former sets the shape with `SPHERE`, the latter requires
the three-body replay fixture. Choose a fresh queue for each job.

```bash
python3 -B rust/reports/9io/check.py | diff -u rust/reports/9io/summary.tsv -
python3 -B rust/reports/9ip/check.py
qsub -q "$QUEUE" -v REVISION=7eaf0ec16659c5472b198673a57dd7f1d427947a,CONTINUATION=8,SPHERE=0 rust/pbs/domain_coupled.pbs
qsub -q "$QUEUE" -v REVISION=7eaf0ec16659c5472b198673a57dd7f1d427947a,CONTINUATION=8,SPHERE=1 rust/pbs/domain_coupled.pbs
qsub -q "$QUEUE" -v REVISION=9ec7c40bb79a0d9271ba6c197923f991c6e9810e rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION=9ec7c40bb79a0d9271ba6c197923f991c6e9810e,DRIVER=606be04db9cbbf2dd1dcb4a9b866178c65e97225,REGION_REPLAY=1 rust/pbs/domain_assemblies.pbs
```

### Distributed rigid rate changes

Reproduce [9iq](reports/9iq/README.md) with the following commands,
choosing the queue at each submission. The ordinary MPI jobs use
the same command as the last one with `REGION_RATES=1` removed for
35 baseline segments or replaced by `REGION_REPLAY=1` for five
segments with a trial join and replay.

```bash
python3 -B rust/reports/9iq/check.py
rev=59200e15e744f9e74e47b8e8982c326952e6df8b
driver=f660a7bd9268fb8fc47e9466fc839234a514766c
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver",REGION_RATES=1 rust/pbs/domain_assemblies.pbs
```

### Rigid worker timings and contact histories

For [9is](reports/9is/README.md), [9it](reports/9it/README.md) and
the Git-only review, choose a queue for each command using the current
free nodes and backlog. Use the same pair of nodes and processor type
when comparing times. The [review](reports/9is/review/335726.log.txt)
also checks the #278 step-2 and step-8 checkpoints and the six
addition geometries. Keep the failure record for 335448.

```bash
driver=bc7cd88f822a4fe342586cdd8d019e5a0edbb72a
qsub -q "$QUEUE" -v REVISION=32fab5485c93f0cb705c2c1e7df7ce740ee4d2be,DRIVER="$driver",SCALE_RIGID=1 rust/pbs/domain_scale.pbs
qsub -q "$QUEUE" -v REVISION=bceb70b0ac11fc50db8498cad1649bfc17a5279f,DRIVER="$driver",SCALE_RIGID=1 rust/pbs/domain_scale.pbs
qsub -q "$QUEUE" -v REVISION=757bb2cb22ab318271e5cd78f49ac84510b8e222,DRIVER="$driver",SCALE_RIGID=1 rust/pbs/domain_scale.pbs
qsub -q "$QUEUE" -v REVISION=c902b06801c133d60639b04836dbd64ec3f01026 rust/pbs/region_review.pbs
```

### Conditional spatial cuts

The first job regenerates the [9iu experiment](reports/9iu/README.md).
The second reads the committed step-2 checkpoint and reruns the
four continuations. Require identical physical digests for matching
starts, independent of measured times.

```bash
rev=a2c483bac6c0305ea736c95ff40761a701015245
driver=1d65e541bb944c8d07e5519a48fb5c720e354936
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver" rust/pbs/rigid_balance.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver",REPLAY=1 rust/pbs/rigid_balance.pbs
python3 -B rust/reports/9iu/check.py | diff -u rust/reports/9iu/summary.tsv -
```

### Spatial rigid template additions

For [9iv](reports/9iv/README.md), refresh the queue choice at every
submission. The original 64 segments used the first driver. The second
driver accepts both PBS and archived paths when reading the checkpoints.

```bash
rev=e04894b5f5827ca59b58251b6ac5b3ea3f4e4f66
driver=aecfc2f66ffdbe2b0296affede6fb306f47c23b1
replay=02a90264f13bac03c7ee92dde129c36c2197534d
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver",REGION_ADDITIONS=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$replay",REGION_ADDITIONS=1,ADD_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9iv/check.py | diff -u rust/reports/9iv/summary.tsv -
```

### Spatial rigid turnover

For [9iw](reports/9iw/README.md) choose an available queue separately
before each submission. Compare `turnover.tsv` and `turnover_components.tsv`
from the first job with their committed copies. The second job reads the
ten archived cuts and resumes them on three different layouts.

```bash
rev=1de75e3a1a9d288b8fcb0af1013a0abb836e4d10
driver=c5d4364f48ff65507662be64bd3d8bc014f3175d
replay=4b64cc5143a52cf591ba0e9c5019aa0535aba156
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver",REGION_TURNOVER=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$replay",REGION_TURNOVER=1,TURNOVER_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9iw/check.py | diff -u rust/reports/9iw/summary.tsv -
```

### Combined spatial rate edits

[9ix](reports/9ix/README.md) uses the 9iw solver. Choose the queue
for each submission from the current availability. Compare both
`combined*.tsv` files and the replay summary to the archived versions.

```bash
rev=1de75e3a1a9d288b8fcb0af1013a0abb836e4d10
driver=599fed03d7f5b2361b2095511a6a4e1c4ce0e853
replay=4f4a11e8dd30c0c23a2e250b1790f5026fe693b1
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver",REGION_TURNOVER=1,TURNOVER_RATES=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$rev",DRIVER="$replay",REGION_TURNOVER=1,TURNOVER_RATES=1,TURNOVER_RATE_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9ix/check.py | diff -u rust/reports/9ix/summary.tsv -
```

### Catalysis during rigid turnover

[9iy](reports/9iy/README.md) separates native and RX1 controls from
the standard, diagnostic and sphere C++ decisions. Check current
availability before each PBS submission and compare the output
`coupled_turnover.tsv` with its named table.

```bash
rev=f8db3154bff60ad82bb129324d05fd673a794000
driver=6cdc8f0a8b33624ea933572442dced1a029a5857
vars=REVISION="$rev",DRIVER="$driver",SUITE=coupled_turnover
qsub -q "$QUEUE" -v "$vars",REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$vars",REFERENCE_JOB=317429.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$vars",REFERENCE_JOB=316507.bcm11,BODY_VOLUME=sphere,SPHERE_JOB=311745.bcm11 rust/pbs/site_switch.pbs
python3 -B rust/reports/9iy/check.py | diff -u rust/reports/9iy/summary.tsv -
```

### Two-site RX1 handoff

The [9iz](reports/9iz/README.md) isolated comparison uses the original
317429 build directory. The second job rebuilds the serial target from
Git and repeats the same comparisons using a diagnostic copy. Refresh
the queue selection for each job. Check the two output tables per build
against their archived versions.

```bash
rev=2ec65a13e9932ab55cf2d669416e84147969dcc8
qsub -q "$QUEUE" -v REVISION="$rev",REFERENCE_JOB=317429.bcm11,ISOLATED=1 rust/pbs/turnover_bridge.pbs
qsub -q "$QUEUE" -v REVISION="$rev" rust/pbs/turnover_bridge.pbs
python3 -B rust/reports/9iz/check.py | diff -u rust/reports/9iz/summary.tsv -
```

### Conditional catalytic release

[9ja](reports/9ja/README.md) uses a distinct choice of active partner
for each auxiliary state and a second schedule where both can bind.
Run from the repository root after selecting a free queue.

```bash
REVISION=69c7067060d3d6ba19d08d7f7d35c3b431e0cecc
DRIVER=0ccf6e5af9e0318d819412b100fa916e1089eead
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/serial_ci.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,SUITE=conditional_release rust/pbs/site_switch.pbs
python3 -B rust/reports/9ja/check.py | diff -u rust/reports/9ja/summary.tsv -
```

Verify the new job's `conditional_release.tsv` against the archived
table. Each row records the active site's history, the cut, fresh
comparisons, three continuation directions and all five counter checks.

### Distributed conditional release

[9jb](reports/9jb/README.md) includes the step-3 manifests and rank
files. Select a queue with four free cores for each submission.

```bash
REVISION=69c7067060d3d6ba19d08d7f7d35c3b431e0cecc
DRIVER=51e85be30fc11cf035146cde16a1705de0bc90ef
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_CONDITIONS=1 rust/pbs/domain_assemblies.pbs
DRIVER=97fc02c566f0d3c1063ed834fa886725c8fd27cc
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_CONDITIONS=1,CONDITIONS_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9jb/check.py | diff -u rust/reports/9jb/summary.tsv -
```

Compare `conditional_domains.tsv` from the first job and `summary.tsv`
from the second job to the respective committed tables. The second job
also needs to report 12 cross-owner joins, 12 resumed releases and
all 168 physical digests.

### Third post-maintenance round

Follow [9jc](reports/9jc/protocol.md). Check for existing producers on
PBS before resuming, especially if the session ended during submission.
Use only missing tests from the plan and keep all recorded attempts.

```bash
qstat -u fengs
dir=rust/reports/9jc
python3 -B rust/tools/round_review.py 9jc --check
python3 -B rust/tools/pbs_receipts.py "$dir/queue.tsv" --previous "$dir/receipts.tsv" >"$dir/receipts.new" &&
    mv "$dir/receipts.new" "$dir/receipts.tsv"
python3 -B rust/tools/round_review.py 9jc --ledger --partial
awk -F '\t' 'NR==FNR{done[$2]=1; next} !($2 in done)' "$dir/queue.tsv" "$dir/plan.tsv"
```

For each remaining row substitute `42c7d464e3bd40890cd892277f0cedc67c61342f`
for `@candidate` and the successful job IDs including `.bcm11` for other
placeholders. Use the exact script at that revision, its listed wall
limit and the best available of the five queues for the requested
resources. Keep one decision per queue in `scheduling/decisions.tsv`.
Verify the complete ledger without `--partial` before final capture.

```bash
REVISION=$(git rev-parse HEAD)
qsub -q "$QUEUE" -v REVISION="$REVISION",STAGE=9jc,MODE=partial rust/pbs/regression_round.pbs
```

Use a committed ledger for each review. For the final capture replace
`partial` with `complete`. Preserve the tables, archives and all three
profile directories. Use `MODE=replay` on the subsequent archive commit.
The previous strict result can be checked with the same review program
at `71bc6ac` using `STAGE=9ir,MODE=replay`. Keep its exit 1.

### Catalytic turnover on spatial owners

The [original test](reports/9jd/README.md) and its replay need four
free CPU slots each. Repeat both controls from the same solver commit.

```bash
REVISION=42c7d464e3bd40890cd892277f0cedc67c61342f
DRIVER=dab2aa13c8874973eb6bab3f237a96ff71c7d041
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_CATALYTIC=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_RATES=1 rust/pbs/domain_assemblies.pbs
DRIVER=106dc6d7e620ef3363ab876c63d6ccba6aaeb4e1
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_CATALYTIC=1,CATALYTIC_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9jd/check.py | diff -u rust/reports/9jd/summary.tsv -
```

Compare the three `catalytic_*.tsv` files against 9jd, both `turnover*.tsv`
files against 9iw and both `combined*.tsv` files against 9ix.
The last job must reproduce 36 saved cuts, 72 continuations, 324 component
records and 504 physical output digests.

### Concurrent compartment transfers

[9je](reports/9je/README.md) compares all starts to the original 316507
executable. Use a free two-core allocation for each of the following.

```bash
REVISION=42c7d464e3bd40890cd892277f0cedc67c61342f
DRIVER=4979e73bf7f1f1c468a13e5e17e5040e99d1548f
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SUITE=multi_crossing rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SUITE=concurrent rust/pbs/site_switch.pbs
python3 -B rust/reports/9je/check.py | diff -u rust/reports/9je/summary.tsv -
```

Compare `groups.tsv`, `group_steps.tsv` and `concurrent.tsv` to 9je.
Preserve all exact flags and the earlier rounded results of 9cc.

### Mixed fiber release seams

[9jf](reports/9jf/README.md) retains all distances and the last common
cuts for #80. The first command below needs only Git and the normal
offline toolchain. The second and third reproduce the initial producer
and its analysis on the cluster. Select a free queue for each job.

```bash
REVISION=42c7d464e3bd40890cd892277f0cedc67c61342f
DRIVER=bc121aabf925cac87358257e4289cac65823cfb4
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",VERIFY_SEAMS=1,GIT_ONLY=1 rust/pbs/fiber_seams.pbs
DRIVER=29a4adda8fdc7c9fe5753023d7b287bdab6a107f
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER" rust/pbs/fiber_seams.pbs
DRIVER=d1100aa99ebbabff36f1925059bd56f3d938ba0e
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",VERIFY_SEAMS=1 rust/pbs/fiber_seams.pbs
```

The original producer reads 316454, including its preserved nonzero
exit. The verification job reads 335918 and checks the three saved
inputs before compressing the fourth. Git-only mode reconstructs 15
paired directories, verifies original distances for 45 frames, restores
both formats and compares the whole archived table. Exit 0 of this
diagnostic confirms the recorded differences. The strict comparison
still has 15 divergent starts.

## Recapture on three tracks

Run [9jg](reports/9jg/README.md) with the input-coordinate correction.
Select the current queue as above. Compare the new file to `tracks.tsv`,
including the original 128-row prefix.

```sh
REVISION=42c7d464e3bd40890cd892277f0cedc67c61342f
DRIVER=751c8b72899db4fe463d9999f79d257d222f47e2
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SUITE=tracks rust/pbs/site_switch.pbs
python3 -B rust/reports/9jg/check.py | diff -u rust/reports/9jg/summary.tsv -
```

## Stateless two-site turnover

[9jh](reports/9jh/README.md) stores all launches in the initial,
`order` and `review` queue files. Select an available queue before
each submission. Replay a row from the repository root with the
matching pinned PBS script. Each `variables` column contains the
solver revision, any separate driver revision and reference IDs.

```sh
REVISION=0d5ad95e8cb04ca02f150db17d4f1ea613e76f63
DRIVER=423edb3d37a0a0d1817bf12d2e4b498f1d519593
qsub -q "$QUEUE" -v REVISION="$REVISION",BODY_TESTS=1 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",SUITE=stateless_turnover,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,STATELESS_TWO=1 rust/pbs/domain_assemblies.pbs
DRIVER=d91a90d82d18b2977c8e2b377182c6de60adb066
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,STATELESS_TWO=1,STATELESS_REPLAY=1 rust/pbs/domain_assemblies.pbs
DRIVER=08cb6b6951c9788133094105a94e472dacdedd3c
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",SUITE=turnover_order,REFERENCE_JOB=316507.bcm11,BRIDGE_REFERENCE=335854.bcm11 rust/pbs/site_switch.pbs
python3 -B rust/reports/9jh/check.py | diff -u rust/reports/9jh/summary.tsv -
python3 -B rust/reports/9iw/check.py --two-sites | diff -u rust/reports/9jh/order/owners.tsv -
```

For the sphere add `BODY_VOLUME=sphere,SPHERE_JOB=311745.bcm11`
to the serial job. Keep the differences in untagged histories.
The replay of six MPI cuts needs only the repository and toolchain.
The serial comparison needs the original binaries in `target/pbs`.

## Mixed soluble turnover

Use the [three-template protocol](reports/9ji/protocol.md) and select
a currently available queue for each job. The archive replay needs
only the tracked model, files and MPI toolchain. The serial controls
also use the indicated original executables in `target/pbs`. Repeat
the box run with reference 317429 for the distinct diagnostic.

```sh
REVISION=22c96817ba8b56bfc93fb8fd30cbde11bc795eb4
qsub -q "$QUEUE" -v REVISION="$REVISION",REGION_TURNOVER=1,TURNOVER_MIXED=1 rust/pbs/domain_assemblies.pbs
DRIVER=b41f8aeb28d642fbdb9f1788d7b6fd3c220e0101
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_REPLAY=1 rust/pbs/domain_assemblies.pbs
DRIVER=af3ccbff55843ac2218057dee2af987d931a6ebd
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SUITE=mixed_bodies rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REFERENCE_JOB=316507.bcm11,SUITE=mixed_bodies,BODY_VOLUME=sphere,SPHERE_JOB=311745.bcm11 rust/pbs/site_switch.pbs
REVISION=fe897a4983b0680139d828b63664cfc224292f13
qsub -q "$QUEUE" -v REVISION="$REVISION",MIXED_BRIDGE=1 rust/pbs/turnover_bridge.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/turnover_bridge.pbs
for stage in 9ji 9jj 9jk
do
    python3 -B rust/reports/"$stage"/check.py | diff -u rust/reports/"$stage"/summary.tsv -
done
```

Require 48 resumed spatial segments from the archive. Keep each
[original comparison](reports/9jj/README.md) and compare only the
return legs for [#295](reports/9jk/README.md). For the last control
compare all four output tables to `rust/reports/9iz`.

## Soluble joins and third particles

Select a currently available queue for each command. Use a queue
with working MPI placement for the domain tests. The serial comparison
uses the original 316507 and 311745 binaries. The Git archive checks
only require the repository and the corresponding toolchain.

```sh
REVISION=1d80ef3bfc53f5b46a33356279743282bfedd160
qsub -q "$QUEUE" -v REVISION="$REVISION",BODY_TESTS=1 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",SUITE=mixed_join,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION=3047cd65cc3458cfa2e81838b7500b22d24a1c3d rust/pbs/join_review.pbs
DRIVER=f8ef47a5601b1a2777fcb8c6cb7af39d910847dd
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,JOIN_TRACE=1 rust/pbs/domain_assemblies.pbs
DRIVER=996ee88ab6c8a78b55baab16717d87d782bc7a3a
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,JOIN_REPLAY=1,TURNOVER_REPLAY=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,JOIN_REPLAY=1,STATELESS_TWO=1,STATELESS_REPLAY=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,JOIN_REPLAY=1,TURNOVER_CATALYTIC=1,CATALYTIC_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9jn/check.py | diff -u rust/reports/9jn/first.tsv -
```

For the other diagnostic cases append `STATELESS_TWO=1` or
`TURNOVER_CATALYTIC=1` to the first domain command as in
[9jn](reports/9jn/queue.tsv). Omit `JOIN_REPLAY` to use the original
three-rank cuts. The revised checks use only two new three-rank cuts.
The 36 two-rank inputs come from [9jd](reports/9jd/cuts.zip).
For an RX1 rebuild at these controls use
`MIXED_BRIDGE=1,MIXED_CONTROL=9jl` with `turnover_bridge.pbs`.

### Different source and sink templates

Use the six ordered directions in [9jr](reports/9jr/protocol.md)
for both direct and selective loss. The serial groups use the original
input, repeated permutations and the same model at restart. For a fresh
run set `REVISION` to a commit containing the drivers and inputs and
select a queue using the live five-queue comparison before each job.

```sh
qsub -q "$QUEUE" -v REVISION="$REVISION",BODY_TESTS=1 rust/pbs/rigid_regions.pbs
edits=REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,SEPARATE_RATES=1
qsub -q "$QUEUE" -v REVISION="$REVISION","$edits" rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION","$edits",SEPARATE_REPLAY=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9jp/check.py --separate | diff -u rust/reports/9jr/summary.tsv -
python3 -B rust/reports/9jt/check.py | diff -u rust/reports/9jt/summary.tsv -
```

The [9jt producer records](reports/9jt/queue.tsv) give the original
reference IDs for box, sphere and diagnostic. Keep their branches
separate. For [#303](reports/9jv/protocol.md), capture a new directed
run, wait for a successful exit and use its full job ID as `REFERENCE_JOB`.

```sh
qsub -q "$QUEUE" -v REVISION="$REVISION",MIXED_BRIDGE=1,MIXED_CONTROL=9jt rust/pbs/turnover_bridge.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",REFERENCE_JOB="$REFERENCE_JOB",FRAME_CHECK=1 rust/pbs/mixed_order.pbs
```

Check each tagged restart against the numbered PDB and XYZ frame. PDB
centers are shifted by half the box width. Keep the rounding allowance
of each writer separate from strict trajectory and generator comparisons.

### Tracked serial retirement order

Use [9jx](reports/9jx/README.md) for the tracked #164 result on
`c242304`. Pass the new directed bridge job ID from the previous
section to the two jobs below. Use its `FRAME_CHECK=1` command without
`MATCH_ORDER` only for the older #303 build.

```sh
qsub -q "$QUEUE" -v REVISION="$REVISION",REFERENCE_JOB="$REFERENCE_JOB",FRAME_CHECK=1,MATCH_ORDER=9jw rust/pbs/mixed_order.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",REFERENCE_JOB=316507.bcm11,SUITE=stateless_turnover,BRIDGE_REFERENCE="$REFERENCE_JOB" rust/pbs/site_switch.pbs
(cd rust/reports/9jx && sha256sum --check matches.sha256)
(cd rust/reports/9jw && sha256sum --check ../9jx/matches.sha256)
```

### Distinct removal rates and observation labels

Use the [serial and MPI controls](reports/9jy/README.md) and the
[box and sphere comparisons](reports/9jz/queue.tsv) to reproduce
two sinks, with or without a source. For a new tracked comparison
use the new directed bridge job for both tracked variants. Check
the declared order of all sinks and the membership of each surviving
and retired ID. For the distributed test, choose an available queue
for one node with four ranks. Use [the recorded driver](reports/9ka/queue.tsv)
to generate the 24 cases. The following command replays existing
[archived inputs](reports/9ka/cuts.zip) on a selected solver. Set
`DRIVER` to a commit containing the cuts and summary.

```bash
python3 -B rust/reports/9jz/check.py | diff -u rust/reports/9jz/summary.tsv -
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,MANY_SINKS=1,MANY_REPLAY=1 rust/pbs/domain_assemblies.pbs
```

The PBS job first rebuilds the summary from the Git archive. Then
it replays step 7 before and after immediate edits and step 9 after
new activity. Require 216 continuations, 504 component comparisons and
1,512 output comparisons. Trajectories include both ends of each
interval and the even steps between them. The two step-7 views need
identical physical states even when their rate fingerprints differ.

### Several rigid sources and spherical release

Use [9kc](reports/9kc/README.md) for the serial reference and
[9ke](reports/9ke/README.md) to compare both sides of the #308
change. Recheck the [9kd](reports/9kd/README.md) cuts by setting
`DRIVER` to `546d9977dd968bc682a138b60da688a1208b49ad` or a later
commit with the archived cuts. Select a four-core queue for the
last command. Use separate PBS jobs for these reruns.

```bash
python3 -B rust/reports/9kc/check.py | diff -u rust/reports/9kc/summary.tsv -
python3 -B rust/reports/9ke/check.py | diff -u rust/reports/9ke/summary.tsv -
qsub -q "$QUEUE" -v REVISION="$REVISION",SUITE=source_release,BODY_VOLUME=sphere,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,MANY_SOURCES=1,MANY_REPLAY=1 rust/pbs/domain_assemblies.pbs
```

## Introducing turnover on a rigid addition

The [9kf log check](reports/9kf/README.md) includes the first failure
for #309. The revised test covers prefixes zero through five, a physical
interval with two sources and three losses, and a final two-source stop.
For a fresh run choose an eligible queue before each submission. Compare
available slots and backlog following [queue selection](#queue-selection).

```sh
python3 -B rust/reports/9kf/check.py | diff -u rust/reports/9kf/summary.tsv -
REVISION=3822f901672272ba80b310f2129b07de9c40e0df
qsub -q "$QUEUE" -v REVISION="$REVISION",ADD_POPULATION=1 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/serial_ci.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/rigid_regions.pbs
DRIVER=2269d20efa17cf10b5ab66f3a419252e9ad9dc76
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,MANY_SOURCES=1,ADDED_SOURCES=1 rust/pbs/domain_assemblies.pbs
```

The [MPI protocol](reports/9kg/protocol.md) uses a fixed two-template
parent. The new addition file introduces C and the population declarations.
Check the first output with all three types before any physical step.

For a standalone replay of [the six cuts per case](reports/9kg/README.md)
use the archived driver. The initial capture relied on producer files.
The replay below uses the copy in Git.

```sh
cmp rust/reports/9kg/summary.tsv rust/reports/9kg/review/summary.tsv
REVISION=3822f901672272ba80b310f2129b07de9c40e0df
DRIVER=e9fa9051bed61854fd9db5b60dc9321a3350eeee
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER",REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,MANY_SOURCES=1,ADDED_SOURCES=1,MANY_REPLAY=1 rust/pbs/domain_assemblies.pbs
```

## Rigid additions after turnover

The [9kh tests](reports/9kh/README.md) compare native v48 and RX1
with RA1. The [9ki driver](reports/9ki/README.md) adds two batches,
then compares stopped and resumed schedules. Run the offline table
checks at the repository root. For fresh PBS jobs choose the least
busy eligible queue for each run.

```sh
python3 -B rust/reports/9kh/check.py | diff -u rust/reports/9kh/summary.tsv -
python3 -B rust/reports/9ki/check.py | diff -u rust/reports/9ki/summary.tsv -
REVISION=9fa9383ea5b7ee86e05fde0d07aff1b3d89e5cba
qsub -q "$QUEUE" -v REVISION="$REVISION",ADD_POPULATION=1 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/serial_ci.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/functional.pbs
qsub -q "$QUEUE" -v REVISION="$REVISION" rust/pbs/rigid_regions.pbs
FLAGS=REGION_TURNOVER=1,TURNOVER_MIXED=1,MIXED_RATES=1,MANY_SOURCES=1,REPEATED_ADDITIONS=1
DRIVER=9479015dc47c9ba5f6bfa4dc34718344ce28b2aa
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER","$FLAGS" rust/pbs/domain_assemblies.pbs
DRIVER=155c06ac843def6675e08272f143ed19d4d0cf19
qsub -q "$QUEUE" -v REVISION="$REVISION",DRIVER="$DRIVER","$FLAGS",BATCH_REPLAY=1 rust/pbs/domain_assemblies.pbs
```

Use `segments.tsv` and `components.tsv` from the producer. The replay
writes `summary.tsv` for comparison with `reports/9ki/review/summary.tsv`.
The parent directory's summary comes from the offline check.

## Inner-wall reaction and transfer history

The [reference](reports/9kj/protocol.md) has three competing particles
inside the compartment. Three outside particles approach the surface.
The [final visitor trace](reports/9ko/review/trace.tsv) verifies both
proposal orders after a rejection. Inspect [the before and after
comparisons](reports/9kp/archive/restarts.tsv) for native handoffs,
both serial directions, last-place differences and #316.

Run the archived comparison under PBS with the available queue in
`QUEUE`. To regenerate the data, retain the numbered 316507 reference
and use the same revision for all children. Use the wall job ID including
the server suffix as `PARENT`. Wait for a successful parent before the
four panels. Each panel covers two seeds at all three clearances.

```bash
qsub -q "$QUEUE" -v REVISION=8c4746fcccd0c901600fe76c1b71c9941ed96e28,REVIEW_CUTS=1 rust/pbs/wall_review.pbs
rev=4744c39999d33881f883d8fd8db6e5e61bed0fb8
ref=316507.bcm11
qsub -q "$QUEUE" -v REVISION=$rev,REFERENCE_JOB=$ref,SUITE=multi_crossing rust/pbs/site_switch.pbs
parent=$(qsub -q "$QUEUE" -v REVISION=$rev,REFERENCE_JOB=$ref,SUITE=wall_crossing rust/pbs/site_switch.pbs)
for part in 0 1 2 3; do
    qsub -q "$QUEUE" -W depend=afterok:"$parent" -v REVISION=$rev,REFERENCE_JOB=$ref,SUITE=wall_cuts,PARENT=$parent,WALL_PART=$part rust/pbs/site_switch.pbs
done
```

Compare each `cuts.tsv` with the corresponding file under
[9kp/review](reports/9kp/review/queue.tsv). Use `WALL_PART=0,WALL_IMPORTS=1`
on a separate child to reproduce the first three cuts across all seeds.
Use `rust/pbs/wall_trace.pbs` with the same `REVISION` and `PARENT` for
the twelve proposal histories.

### Crowded parallel tracks

Run [9kr](reports/9kr/README.md) on a freshly selected queue for each
job. Use the original 316507 binary verified by the producer. The
second job reads the committed 343971 outputs and both runs of the
diagnostic have the same grouped verdicts. For a direct comparison
with a fresh producer, compare both crowd TSV files independently.

```bash
qsub -q "$QUEUE" -v REVISION=0e94f674bb970bbbe1104bd624882addc7907991,DRIVER=aa7ee152657f57881453ff07d2efba5a3b86417a rust/pbs/fiber_crowd.pbs
qsub -q "$QUEUE" -v REVISION=5e453343a8cc9cbddd3c515ad586c2481747dd44 rust/pbs/fiber_crowd_review.pbs
for table in first history matches; do
    cmp "target/pbs/$REVIEW.bcm11/$table.tsv" "rust/reports/9kr/check/$table.tsv"
done
```

The imported generator column begins one step after the cut.
Use `parent` for a comparison against the incoming C++ trajectory.
Use `import` for comparison against uninterrupted Rust. Do not treat a
rejected incoming frame as an executed continuation.

## Original planar returns

[9jq](reports/9jq/README.md) completes the 16 original continuations from
the [9jo parents](reports/9jo/README.md). From the repository root,
check the cumulative tables and recreate the terminal output on PBS.

```bash
python3 -B rust/reports/9jq/summary.py | diff -u rust/reports/9jq/summary.tsv -
qsub -q "$QUEUE" -v REVISION=962b41f898eb0774cdd102ebe5849870feb9a1d0,ROW_ARCHIVE=terminal,COMPLETE=1 rust/pbs/plane_finished.pbs
```

This uses only Git and checks the generator records, counts, coordinates,
actual request pairs, reference values and stored integral results. The
archived original pre-edit input and generator come from 9jo. To read
the original compute output again, set `ROW_JOBS=336508` in place of
`ROW_ARCHIVE=terminal` and keep `COMPLETE=1`. To repeat the full
calculation with the original inputs including the #302 logging behavior,
retain the 316507 reference tree and submit the pinned driver once.

```bash
git show f50b965dbc8fa4f29cc0ddb41ce255515dc64ab7:rust/pbs/plane_demand.pbs > target/pbs/plane-336508.pbs
qsub -q "$QUEUE" -v REVISION=f50b965dbc8fa4f29cc0ddb41ce255515dc64ab7 target/pbs/plane-336508.pbs
```

The original job finished. A routine replay needs no new integration.
To verify a fresh producer instead, use its numeric job ID in `ROW_JOBS`.
Preserve timestamps and the winning worker of each shared evaluation as
run-specific evidence. Compare the physical values and identifiers.

## Two-site mobility after births

The [9ku review](reports/9ku/README.md) uses both sides of #309 and
the two serial controls. To repeat the verification without the
original run directories, choose each queue independently and run

```bash
REV=31fb2db364aa7269820c793bd48a341e82541792
qsub -q "$QUEUE" -v REVISION="$REV",RECHECK=1 rust/pbs/turnover_channels.pbs
qsub -q "$QUEUE" -v REVISION="$REV",BODY_TESTS=1 rust/pbs/rigid_regions.pbs
qsub -q "$QUEUE" -v REVISION="$REV",ADD_POPULATION=1 rust/pbs/rigid_regions.pbs
```

The first job compares the two archives with the committed contact,
step and serial tables. The other two jobs check the public simulation
and addition paths. For fresh simulations see the [before and after
commands](reports/9ku/queue.tsv) and [serial controls](reports/9ku/control/queue.tsv).
The latter require the 344512 and 344524 inputs and C++ 316507 and 311745.

## Crowded fiber release cuts

Use [the saved 9kt inputs](reports/9kt/README.md) to reproduce the three
cuts for every first difference in 9kr. Pick an available queue for
each command using the current allocations and eligible backlog.

```bash
REV=0e94f674bb970bbbe1104bd624882addc7907991
DRIVER=fc68d7eadb574bc51334fd741c7c7e42c783b2f1
qsub -q "$QUEUE" -v REVISION="$REV",DRIVER="$DRIVER",BRANCH_REPLAY=1 rust/pbs/fiber_branch.pbs
```

After PBS completes, compare `cuts.tsv`, `branches.tsv` and `frames.tsv`
in its result directory with the three tracked tables in `rust/reports/9kt`.

## Two-site conditional geometry

Use the corrected test at `af17b00b`. The full and compact 144-row
tables must both equal 9ja. Compare the distributed table to 9jb,
including the migration, generator and observation checks in the driver.

```bash
REV=af17b00b23d6f5b082aec854390bf509edf9bc38
ARGS=REVISION="$REV",SUITE=conditional_release,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11
qsub -q "$QUEUE" -v "$ARGS" rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$ARGS",COMPACT_CONDITIONS=1 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v REVISION="$REV",REGION_CONDITIONS=1,COMPACT_CONDITIONS=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REV",ADD_POPULATION=1 rust/pbs/rigid_regions.pbs
python3 -B rust/reports/9kv/check.py | diff -u rust/reports/9kv/summary.tsv -
```

## Worker checkpoints and mobility

For [9kw](reports/9kw/README.md) repeat the complete worker comparison
and the 600-state check. [9ky](reports/9ky/README.md) verifies every
changed frame from the three fresh controls and five archive families.
The raw comparisons in the last two commands use only tracked files.
Choose an eligible queue afresh for each command.

```bash
REV=0e94f674bb970bbbe1104bd624882addc7907991
DRIVER=7427bceb59c4a142a2c4fd71e5cf0c90befbf997
qsub -q "$QUEUE" -v REVISION="$REV",DRIVER="$DRIVER",POINT_SET=rigid_rates_turnover rust/pbs/point_workers.pbs
qsub -q "$QUEUE" -v REVISION="$REV",DRIVER=871279068856f213bba1ed9ab3dd45b0d1a83c73 rust/pbs/rate_history.pbs
qsub -q "$QUEUE" -v REVISION=29dfa7df3b72d1ea99c878ca2bc7477875a01782 rust/pbs/verify_rate_history.pbs
qsub -q "$QUEUE" -v REVISION=d5d055ead0ac940dffe9339033774d0c1253422b,HISTORY_AUDIT=1 rust/pbs/component_history.pbs
```

Use the [five checked argument sets](reports/9ky/review/queue.tsv)
to recover the MPI controls. Each run must reproduce its corresponding
`summary.tsv` and `replay_history.tsv` in
[the checked table set](reports/9ky/review). The default comparison
for these five jobs checks the original cut and the new continuation
digests. Use `HISTORY_REPLAY=original` only with the old control.
`HISTORY_REPLAY=capture` writes prospective data for a separate
comparison and cannot establish a passing replay.

## Shared catalysts on rigid additions

[9kx](reports/9kx/README.md) starts from a parent with two products
and an existing catalytic switch. [9kz](reports/9kz/README.md) moves
the continuation between owners, including the immediate and delayed
addition of E. Use the original reference jobs for the C++ comparison.
Use the listed solver and driver for the MPI run from the repository.

```bash
REV=38b8db15e21935d8abd5b2acc054a673233d259a
DRIVER=c2c2c90480ed356f0e651e370762f27749be8d75
ARGS=REVISION="$REV",DRIVER="$DRIVER",SUITE=added_catalysts,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11
qsub -q "$QUEUE" -v "$ARGS",COMPACT_CONDITIONS=1 rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$ARGS",COMPACT_CONDITIONS=1,ACTIVE_CATALYSTS=1 rust/pbs/site_switch.pbs
DRIVER=f19e3a171d6925a7208251a00c920fe09a156357
qsub -q "$QUEUE" -v REVISION="$REV",DRIVER="$DRIVER",REGION_ADDITIONS=1,ADDED_CATALYSTS=1,COMPACT_CONDITIONS=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9kx/check.py | diff -u rust/reports/9kx/summary.tsv -
python3 -B rust/reports/9kz/check.py | diff -u rust/reports/9kz/summary.tsv -
```

Repeat with `COMPACT_CONDITIONS=0`. The spelling must not change the
measured physical outputs or component digests. Checkpoint writer
identities change when the model first reads a different input.

## New state changes on a rigid parent

[9la](reports/9la/README.md) and [9lb](reports/9lb/README.md) use
the same parent as the catalytic additions. The two extra switches
come from the new D and E batches. On a fresh PBS checkout use a
currently available CPU queue for each command. For the MPI run
also check the launch history for this script. Repeat each with
`COMPACT_CONDITIONS=0` and `COMPACT_CONDITIONS=1`.

```bash
REV=4fc3277897069e259b55d615fad6c144ac932f79
DRIVER=e5c2dc62c89dbb96765707566b3c7d9e60ca407f
ARGS=REVISION="$REV",DRIVER="$DRIVER",SUITE=added_catalysts,REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11,LATE_SWITCH=1
qsub -q "$QUEUE" -v "$ARGS",COMPACT_CONDITIONS=1 rust/pbs/site_switch.pbs
DRIVER=d559cca606e27a86012a0dd174e91b2707b841f3
ARGS=REVISION="$REV",DRIVER="$DRIVER",REGION_ADDITIONS=1,ADDED_CATALYSTS=1,LATE_SWITCH=1
qsub -q "$QUEUE" -v "$ARGS",COMPACT_CONDITIONS=1 rust/pbs/domain_assemblies.pbs
qsub -q "$QUEUE" -v REVISION="$REV",ADD_POPULATION=1 rust/pbs/rigid_regions.pbs
python3 -B rust/reports/9la/check.py | diff -u rust/reports/9la/summary.tsv -
python3 -B rust/reports/9lb/check.py | diff -u rust/reports/9lb/summary.tsv -
```

For #328 use `4df0e4a851d9d341f12f3f287a722a343d936455` for the
failing Rust test. For #329 use `6ec144a911155729db310533bb2dcee57df78e45`
with the serial comparison. Retain the completed rows and the first
difference in each direction. The corresponding [original
receipts](reports/9la/bridge/receipts.tsv) contain both nonzero exits.

## Editing rates on an explicit plane

[9lc](reports/9lc/README.md) covers v9, v16 and v19 together. Keep the
[9ld](reports/9ld/README.md) starting poses and the exact edit order.
For [9le](reports/9le/README.md), choose an available queue at each
submission. Retain the serial C++ target of 316507.

```bash
REV=cf5d3f0e76c542634fcf49cd54912e4a9d8427ed
DRIVER=e64149c7352255e86bba88ebe5b05b24a2071b3a
qsub -q "$QUEUE" -v REVISION="$REV",PLANE_RATES=1 rust/pbs/rigid_regions.pbs
ARGS=REVISION="$REV",DRIVER="$DRIVER",SUITE=explicit_rates,REFERENCE_JOB=316507.bcm11
qsub -q "$QUEUE" -v "$ARGS",PLANE_EDIT=slow rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$ARGS",PLANE_EDIT=stop rust/pbs/site_switch.pbs
python3 -B rust/reports/9le/check.py | diff -u rust/reports/9le/summary.tsv -
```

Use `bd5186581302c85fab63e954e0cbd070ea3caa14` with this driver
for the earlier rejected conversions. Compare every incoming, first
and later verdict even when PBS reports zero. Read the floor lift
before interpreting a seed 17 contact. The twelve slow cases retaining
a prior table must use v49 at both edits. A stop retires the contact.
The two schedules have the same five physical and generator digests
for these ten steps.

## Multiple compartment transfers

[9lg](reports/9lg/README.md) and [9lh](reports/9lh/README.md) cover
separate rate changes, ongoing dimers and TX1 exchange. Select a free
queue for each submission. The two [9li](reports/9li/README.md)
tables cover six seeds each. Keep 316507 unchanged.

```bash
REV=7acc5acb08e31846e888883db77c425413def985
DRIVER=d8f9a398ecd5fa0261bfd1ea19041633522b6049
qsub -q "$QUEUE" -v REVISION="$REV",COMPARTMENT_TESTS=1 rust/pbs/rigid_regions.pbs
ARGS=REVISION="$REV",DRIVER="$DRIVER",SUITE=compartment_partners,REFERENCE_JOB=316507.bcm11
qsub -q "$QUEUE" -v "$ARGS",COMPARTMENT_SET=paired rust/pbs/site_switch.pbs
qsub -q "$QUEUE" -v "$ARGS",COMPARTMENT_SET=resident rust/pbs/site_switch.pbs
python3 -B rust/reports/9li/check.py | diff -u rust/reports/9li/summary.tsv -
```

Check all s1, s2, s3, s6, back3 and back6 fields. Inbound must be
`ok` for the paired cases. A `resident` value excludes fresh C++
startup for the unpaired species under #335. For a direct replay of
a saved TX1 writer choose a directory in `rust/reports/9li/review`,
use its matching `.txt` and `.bin` files and recover the order of
edits from [the driver](pbs/compartment_partners.py). BR1 on the
cutoff line and TX1 on the geometry line have different roles.

## Spatial compartment transfers

Follow [queue selection](#queue-selection) separately before each
submission. Use the original six-template input and the driver that
checks empty contact history on an immediate save. Keep pending contact
controls under [9iq](reports/9iq/README.md).

```bash
solver=097ec2e85ae7e3193e0ef98e564248023fcbb8ed
driver=f99b7c39723a70415650fc8cca80cd2085b134d4
qsub -q "$Q" -v REVISION=$solver,REGION_TRANSFERS=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,REGION_PASSAGES=1 rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9lk/check.py | diff -u rust/reports/9lk/summary.tsv -
```

The first job runs [three checks](reports/9lj/README.md). Compare
`domain_passages.tsv` and `transfers.tsv` in the second job's run
directory against [9lk](reports/9lk/README.md). Keep #339 with the
failed run. The sparse run changes the sampling interval, so compare
its selected poses and complete transfer history to the dense run.

## Spherical compartment ensemble

Use a four-core node after [choosing a queue](#queue-selection).
The solver includes the paired runner. [The protocol](reports/9ll/protocol.md)
fixes all 22 tests and 8,192 paired seeds. PBS 347010 matches the
three layouts and archives one copy of the shared sample.

```bash
solver=5fae5c6b4c931932abd32dad889c8b6a897ca489
qsub -q "$Q" -v REVISION=$solver rust/pbs/domain_transfer.pbs
```

To recompute only the intervals from Git, run this command on a
compute node from the repository root.

```bash
python3 -B rust/reports/9ll/compare.py rust/reports/9ll/metrics.tsv.gz | diff -u rust/reports/9ll/intervals.tsv -
```

## Live legacy slab peers

Select an eight-core node using [queue selection](#queue-selection).
The [paired MPI script](pbs/legacy_domains.pbs) builds the C++ class
methods from 8159fc9 and runs the new controls and the prior layouts.
Use both executables supplied by the script. Check the three new tables
in [9lm](reports/9lm/README.md) and their final job receipt.

```bash
solver=a6d5e6036a7b36a1aec61d95c9597e22e1d8ee6f
qsub -q "$Q" -v REVISION=$solver rust/pbs/legacy_domains.pbs
python3 -B rust/reports/9lm/check.py | diff -u rust/reports/9lm/summary.tsv -
```

## Several catalysts on the plane

Use [queue selection](#queue-selection) for each job. Preserve the
316507 reference digest in the log. Compare every field of the resulting
`plane_catalysts.tsv` with the corresponding [corrected table](reports/9lp/review).
Keep [#341](reports/9lo/README.md) and [#342](reports/9lq/README.md)
with their original versions.

```bash
solver=5604e8a1dd27ff1f9a46f3d6e7bea93691abb0ce
driver=cf8306c7fc624aef1bcc3bd2622b7ac3726a7e91
qsub -q "$Q" -v REVISION=$solver,PLANE_RATES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_catalysts,PLANE_EDIT=slow,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_catalysts,PLANE_EDIT=stop,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
python3 -B rust/reports/9lp/check.py | diff -u rust/reports/9lp/summary.tsv -
qsub -q "$Q" -v REVISION=7a43552ed1b1d8bc1acc9a6de1e3a1c79bd1bd67,PLANE_RATES=1 rust/pbs/rigid_regions.pbs
```

## Concurrent plane and adapter starts

Select a queue per job. Keep both output tables of each
[9ls run](reports/9ls/ci/queue.tsv). Compare `plane_multi.tsv` and
`plane_steps.tsv` to `slow.tsv` and `slow_steps.tsv` or their stop
counterparts. The checker uses the successful prefix of 9lr.

```bash
solver=709e45512482fc5441c92395218b4925d75657be
driver=5675d7a8a931a074243741be4a6f65eb4f9ef363
qsub -q "$Q" -v REVISION=$solver,PLANE_RATES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_multi,PLANE_EDIT=slow,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_multi,PLANE_EDIT=stop,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
python3 -B rust/reports/9ls/check.py | diff -u rust/reports/9ls/summary.tsv -
```

## Concurrent worker comparisons

Choose an MPI-capable queue before each submission. Keep the full
`multi_workers.tsv` from each job and compare with the corresponding
[9lt reference](reports/9lt/README.md).

```bash
solver=709e45512482fc5441c92395218b4925d75657be
driver=1afaad16b605f8f2f30c8f94724a93057b411c96
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,POINT_SET=plane_multi rust/pbs/point_workers.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,POINT_SET=passages rust/pbs/point_workers.pbs
python3 -B rust/reports/9lt/check.py | diff -u rust/reports/9lt/summary.tsv -
```

## Spatial plane owners

Use [queue selection](#queue-selection) for each job and an MPI queue
for the 16-core spatial suite. The [9lu job](reports/9lu/README.md)
requires the archive correction to load the upstream input files.
Compare the complete `space.tsv` with the [recorded file](reports/9lu/review/space.tsv).

```bash
solver=263b691b1f28ede3cb577f715efaa0b1a093c6f7
driver=b916e31303d5b4de490c1b7a708847f35a831964
qsub -q "$Q" -v REVISION=$solver rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver rust/pbs/space.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
python3 -B rust/reports/9lu/check.py | diff -u rust/reports/9lu/summary.tsv -
```

## Distributed membrane trajectories

Use an MPI queue for each [9lv job](reports/9lv/queue.tsv). Keep
`domain_plane.tsv` and `plane_events.tsv` under the schedule name and
its `_steps` suffix. Compare against the [archived rows](reports/9lv/README.md).

```bash
solver=263b691b1f28ede3cb577f715efaa0b1a093c6f7
driver=800fc6626bf202a4ea40c2e08484773bcbda901e
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,REGION_PLANE=1,PLANE_EDIT=slow rust/pbs/domain_assemblies.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,REGION_PLANE=1,PLANE_EDIT=stop rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9lv/check.py | diff -u rust/reports/9lv/summary.tsv -
```

## Paired membrane ensemble

Choose a four-core MPI queue. Use the [registered settings](reports/9lw/protocol.md)
and recheck the [10 intervals](reports/9lw/intervals.tsv) on PBS.
The script compares all three sample files before running the analysis.
Retain any failed comparison.

```bash
solver=9c0b188bb32d418d3803235898175b475b7801fc
qsub -q "$Q" -v REVISION=$solver,REGION_LOCALIZATION=1 rust/pbs/domain_transfer.pbs
```

Compare the job's `metrics.tsv.gz` and `intervals.tsv` against
[9lw](reports/9lw/README.md). The default transfer study uses
the independent [9ll](reports/9ll/README.md) protocol.

## Sixth post-maintenance regression

The [9lf report](reports/9lf/README.md) contains the full ledger and
[stage mapping](reports/9lf/priorities.tsv). Read the mapping beside
the separate [historical baseline](PRIORITIES.tsv). Each row names
the solver and the driver or review commit. The two consumers of
the serial package inherit their producer revision. Verify the archive
on PBS with a queue chosen at submission time.

```bash
python3 -B rust/tools/round_review.py 9lf --check
python3 -B rust/tools/round_review.py 9lf --ledger
python3 -B rust/tools/round_priorities.py 9lf --check
python3 -B rust/tools/feature_matrix.py --check
qsub -q "$Q" -v REVISION=a208941ba58ede67d9ca75e8b492fe49e8cfb278,STAGE=9lf,MODE=replay rust/pbs/regression_round.pbs
```

For a new round copy the stage selectors and extend
[additional_priorities.tsv](reports/9lf/additional_priorities.tsv)
with specific controls. After the final review and replay use
`python3 -B rust/tools/round_priorities.py "$STAGE" > "rust/reports/$STAGE/priorities.tsv"`.
Change `LATEST` in the matrix generator and regenerate the matrix.
Leave the `ROUND` constant on the historical 9gc handoff.

## Adding explicit plane catalysts

Choose the current queue for each job. Use the original 316507 binary
identified by the driver. Keep the [9lx](reports/9lx/README.md) suite
and [9ly](reports/9ly/README.md) histories separate from the later
transition schedule correction.

```bash
solver=109232ac02e05b13e65cf5704ed34524f7109e48
driver=3a90210cc39012eef2104f29428896da8c8c8d44
qsub -q "$Q" -v REVISION=$solver,PLANE_RATES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_add,REFERENCE_JOB=316507.bcm11,PLANE_EDIT=slow rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,SUITE=plane_add,REFERENCE_JOB=316507.bcm11,PLANE_EDIT=stop rust/pbs/site_switch.pbs
python3 -B rust/reports/9ly/check.py | diff -u rust/reports/9ly/summary.tsv -
```

## Distributed catalyst insertion

Use the same driver for both [9lz](reports/9lz/README.md) and
[9ma](reports/9ma/README.md). Select a queue for each launch. To
reproduce the missing output use the 9lx solver with this driver.

```bash
solver=bccb329dc0de6a2f56976e3cf859b47e8b464694
driver=7c6e5379f207e77df80c051fef28f05f47572e9f
qsub -q "$Q" -v REVISION=$solver,PLANE_RATES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,REGION_PLANE=1,PLANE_ADDITIONS=1,PLANE_EDIT=slow rust/pbs/domain_assemblies.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,REGION_PLANE=1,PLANE_ADDITIONS=1,PLANE_EDIT=stop rust/pbs/domain_assemblies.pbs
python3 -B rust/reports/9ma/check.py | diff -u rust/reports/9ma/summary.tsv -
```

## Implicit surface batches

Pick a queue independently before each launch. Use 316507 and 311745
for the current and historical programs. The [first suite](reports/9mb/README.md)
compares the original single-template sequences with the corrected
carrier placement. The archived replay needs only the tracked files.

```bash
solver=5441023428e7bd88e8bb483e5332a86516f4c889
ref=REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11
qsub -q "$Q" -v REVISION=$solver,SURFACE_BATCHES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
qsub -q "$Q" -v REVISION=$solver,$ref,SUITE=surface_sequence rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver,$ref,SUITE=surface_exchange rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=1b277fb150d0d3063178c80b3b5ecaa53bc22f3f rust/pbs/rod_insertion_audit.pbs
python3 -B rust/reports/9mb/check.py | diff -u rust/reports/9mb/replay/changes.tsv -
```

Use both `shape=box` and `shape=sphere` below. The original
[plain reload](reports/9mc/README.md) and [additive restart](reports/9md/README.md)
comparisons both exit 1. The second recipe has unavailable original
observations. Use the archived [9me](reports/9me/README.md) inputs
to replay each available observation on later candidates.

```bash
driver=95789f1a8b5dc46505d1816cb4dffd23a1865ac7
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,$ref,SUITE=surface_batches,BATCH_SHAPE=$shape rust/pbs/site_switch.pbs
python3 -B rust/reports/9mc/check.py | diff -u rust/reports/9mc/summary.tsv -
driver=8c1f6d19084c038a649ca877295a3a83f1139053
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,$ref,SUITE=surface_insertion,BATCH_SHAPE=$shape rust/pbs/site_switch.pbs
solver=c902d01f334ec37dcf60ec897df972e4c1d0de45
driver=17892d8d784b555576dc5d8fd53d0716acc99080
qsub -q "$Q" -v REVISION=$solver,SURFACE_BATCHES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,$ref,SUITE=surface_recorded,BATCH_SHAPE=$shape rust/pbs/site_switch.pbs
```

## Ending a serial placement comparison

The [9mf controls](reports/9mf/README.md) include rate identities
on both sides of an addition. Choose a queue for each launch.

```bash
solver=b3075d2320eaf6759285ddfbd5be67446a2a381b
driver=94929ec4fbad7412a9ac04058ed947c138d11d1c
ref=REFERENCE_JOB=316507.bcm11,SPHERE_JOB=311745.bcm11
qsub -q "$Q" -v REVISION=$solver,SURFACE_BATCHES=1 rust/pbs/rigid_regions.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/serial_ci.pbs
qsub -q "$Q" -v REVISION=$solver rust/pbs/functional.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,$ref,SUITE=surface_batches,BATCH_FINISH=1,BATCH_SHAPE=box rust/pbs/site_switch.pbs
qsub -q "$Q" -v REVISION=$solver,DRIVER=$driver,$ref,SUITE=surface_batches,BATCH_FINISH=1,BATCH_SHAPE=sphere rust/pbs/site_switch.pbs
python3 -B rust/reports/9mf/check.py | diff -u rust/reports/9mf/summary.tsv -
```

### Distinct terminal states at an explicit plane

Replay [9mh](reports/9mh/receipts.tsv), [9mi](reports/9mi/receipts.tsv)
and [its MPI jobs](reports/9mi/mpi/receipts.tsv) from their queue.tsv
records. Use the recorded REVISION and DRIVER and select a currently
available queue. The serial comparison needs the successful unmodified
316507 program. Use PLANE_TARGETS=1 for P and Q, omit it to replay the
single-target control. With REGION_PLANE=1 the MPI driver uses the same
seed 123 geometries as the serial case. The suffix check runs from
step 5 on a different rank layout. The [offline replay](reports/9mi/check.py)
needs only the committed tables.

```sh
python3 -B rust/reports/9mi/check.py | diff -u rust/reports/9mi/summary.tsv -
```

For [9mj](reports/9mj/README.md) use its ci/queue.tsv to exercise
the corrected solver. Its parent directory keeps the two separate
failures for #355 and #354. Serial CI includes the independent enumeration
of the two-target assignment problem. The directed test creates two real
contacts, checks a valid round trip, then moves a saved conversion onto
a different label and requires the restart reader to reject the total.

### Plane-first reaction declarations

Use the [9mk corrected checks](reports/9mk/ci/queue.tsv) for #356
and [9mm directed checks](reports/9mm/ci/queue.tsv) for #358.
The [9ml records](reports/9ml/README.md) separate missing originals
from complete records rejected on import. The
[9mm replay](reports/9mm/replay/queue.tsv) uses PLANE_RECORDED=1,
PLANE_FIRST=alt or both and PLANE_EDIT=slow or stop with
PLANE_TARGETS=1. Select the queue at submission time. The
driver reads the committed inputs and available original checkpoints.
The two returns per case use the unmodified 316507 executable.
Leave PLANE_SOURCE unset for regular replay.

```sh
python3 -B rust/reports/9ml/check.py | diff -u rust/reports/9ml/summary.tsv -
python3 -B rust/reports/9mm/check.py | diff -u rust/reports/9mm/summary.tsv -
```

### Successive plane transitions

[9mn](reports/9mn/README.md) and [9mo](reports/9mo/README.md)
exercise both paths with two rate schedules. The stored 9mo results
include the original 48 unequal imports. Replay [the fixed starts](reports/9mp/README.md)
using the variables in [9mt/audit](reports/9mt/audit/queue.tsv) and
`rust/pbs/site_switch.pbs`. Keep both the solver and driver revisions
and select a currently available PBS queue. Compare runs.tsv, audit.tsv
and cascade_steps.tsv to the rate, rate_audit and rate_steps files.
[9mr](reports/9mr/README.md) and [9ms](reports/9ms/README.md)
use the same six starts to isolate the two projections. The [controls](reports/9mt/control/queue.tsv)
cover earlier products and additions. Verify the archived tables with

```bash
for stage in 9mo 9mp 9mr 9ms 9mt; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

### Distributed conversions and branch additions

Use [9mw/queue.tsv](reports/9mw/queue.tsv) and the archived driver to
run the two MPI jobs with the live queue choice. Collect domain_cascade.tsv,
cascade_events.tsv and placements.tsv. [9mu](reports/9mu/README.md)
and [9mv](reports/9mv/README.md) retain the two earlier placement
failures. For 9mu only, use `python3 -B rust/reports/9mu/placement.py target/pbs/347730.bcm11`
for the slow placement table and 347732 for stop. In [9mx](reports/9mx/queue.tsv)
collect added.tsv and events.tsv for both schedules and compare the
[control pair](reports/9mx/control/queue.tsv) with 9ly. Replay the
recorded tables and their original placement outcomes using

```bash
for stage in 9mu 9mv 9mw 9mx; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

### Repeated catalyst sites and unequal rates

Use the solver and driver revisions in the individual PBS queue
tables. The [9mz](reports/9mz/protocol.md) original and
[9na](reports/9na/series/queue.tsv) revised histories use
SUITE=plane_series, each with slow and stop. [9nb](reports/9nb/README.md)
keeps the ambiguous initial writer check. [9nc](reports/9nc/protocol.md)
introduces SECOND_RATE on a single unedited path. Keep the first
[9nd](reports/9nd/README.md) incomplete run. Replay both rates and
the original 72 starts using [9ne/rates](reports/9ne/rates/queue.tsv)
and [9ne/series](reports/9ne/series/queue.tsv). [9ng](reports/9ng/queue.tsv)
uses SERIES_TRACE=1 for both writers. Only the diagnostic changes
SATURATED_REFERENCE. Both checks save the results of 316507 separately.
The comparisons read positive-time observations, the step-zero copies
and the first eleven XYZ frames (0 to 10). The original may include
one additional step. Verify each comparison using

```bash
for stage in 9mz 9na 9nc 9nd 9ne 9ng; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
python3 -B rust/reports/9nf/check.py | diff -u rust/reports/9nf/audit/changes.tsv -
```

[9nf](reports/9nf/README.md) uses the two adjacent versions listed
in [queue.tsv](reports/9nf/queue.tsv). Run the [PBS collection](reports/9nf/audit/queue.tsv)
only with all six original run directories available. The saved ZIP
supports the offline check from a Git checkout. Use the resulting
stock.tsv and after.tsv for future prefix comparisons. Keep the
original 9mg decisions attached to its original manifest.

## Consecutive edits across two cuts

Use a queue selected from the current capacity and backlog for each
job. The MPI jobs require four slots. Reuse the original archived
316507 executable for the serial return. The [9mg replay](reports/9mg/README.md#reproduction)
runs separately and retains the two changes under #367 and the count
under #370. Check the review selector with `python3 -B rust/tools/test_round_priorities.py`.

```bash
rev=d2ab6ba962e3393f74c69d790e062623077eb847
driver=a3a8d35b54b0b52c9240a222d308d415e4e08d8f
qsub -q "$Q" -v REVISION=$rev,DRIVER=$driver,REGION_PLANE=1,PLANE_SERIES=1,PLANE_EDIT=slow rust/pbs/domain_assemblies.pbs
qsub -q "$Q" -v REVISION=$rev,DRIVER=$driver,REGION_PLANE=1,PLANE_SERIES=1,PLANE_EDIT=stop rust/pbs/domain_assemblies.pbs
driver=b576df952d896d7baa881c294e7fc6538684fa8b
qsub -q "$Q" -v REVISION=$rev,DRIVER=$driver,SUITE=series_reopen,PLANE_EDIT=stop,REFERENCE_JOB=316507.bcm11 rust/pbs/site_switch.pbs
python3 -B rust/reports/9nh/check.py | diff -u rust/reports/9nh/summary.tsv -
python3 -B rust/reports/9ni/check.py | diff -u rust/reports/9ni/summary.tsv -
```

[9nh](reports/9nh/README.md) compares regional decompositions within
the same seed. [9ni](reports/9ni/README.md) compares serial histories
after stopping and reopening the third reaction at step two.

## Conversion and attachment

Run these PBS cases individually. Recheck current free nodes and
backlog in the five work queues before setting Q for each case.
The reference is 316507. The following function reuses the exact
solver, test driver and options recorded in a stage. Only the queue
is chosen again. For example, use the final three commands for the
serial sensitivity run, stock audit and orientation control.

```bash
submit_recorded_groove_test() {
    local stage="$1" id="$2" script variables
    script=$(awk -F '\t' -v id="$id" '$1==id {print $4}' "rust/reports/$stage/queue.tsv")
    variables=$(awk -F '\t' -v id="$id" '$1==id {print $5}' "rust/reports/$stage/queue.tsv")
    test -f "$script" && test -n "$variables" &&
        qsub -q "${Q:?choose a queue}" -v "$variables" "$script"
}
submit_recorded_groove_test 9nl 348018
submit_recorded_groove_test 9ns 348040
submit_recorded_groove_test 9ns 348041
```

Other stage and ID pairs for the same function are 9nj 348012,
9nj 348013, 9nk/review 348017, 9nm 348019, 9no 348026, 9nq 348028
through 348030, 9nr 348034, 9nr/review 348035 through 348037 and
9nr/ci 348038 and 348039. Run the full 16,384-seed comparisons
inside [domain_transfer.pbs](pbs/domain_transfer.pbs). The two
serial modes share the same regional sample. Verify the smaller
joined tables from the repository root with

```bash
for stage in 9nm 9no 9nq 9nr 9ns; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

The [orientation diagnostic](reports/9ns/README.md) changes only a
temporary copy of associate_box.cpp. Keep its results separate.

## Regional anchor release

Use [the recorded PBS function](#conversion-and-attachment) for
9nt 348043, 9nt/ci 348047 and 348048, 9nu/review 348049, 9nv/check
348056 and 348057, and 9nw 348059. The MPI runs require four slots.
Keep the initial failed inputs under 9nu, 9nv and 9nv/review.

```bash
for stage in 9nu 9nv 9nw; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

[9nw](reports/9nw/README.md) checks both endpoints in the individual
rank files on either side of the repartition. The prior stationary
case is an independent check of the merged counts and transitions
starting at step three.

### Adding new residents and reversible compartment channels

Use [9nx](reports/9nx/README.md) for the three overlapping test
suites. The continuation and rank checks use the solver at
`06c6a677`. Each [queue](reports/9ny/queue.tsv) gives the driver,
solver and switches for that stage. Use four slots for 9nz and 9oc.
Recount changes by ID, using each selected continuation only once.

```bash
for stage in 9ny 9ob 9nz 9oc; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

The first two use the stage-specific convention from the stock
continuation files. The distributed tests compare the event IDs and
directions to the labels in every rank-merged frame. See [9oc](reports/9oc/README.md)
for actual transitions on the third channel.

### Resident contacts from time zero

[9of](reports/9of/README.md) uses `SUITE=compartment_contacts` in
`site_switch.pbs`, two cores and reference 316507. [9oh](reports/9oh/README.md)
uses `REGION_PASSAGES=1,PASSAGE_CONTACTS=1` in `domain_assemblies.pbs`
with four slots. The successful reader needs the #385 fix.
Preserve [9oe](reports/9oe/README.md) and [9og](reports/9og/README.md).

```bash
for stage in 9of 9oh; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

The reader test `observations_before_the_first_sample_keep_the_header_without_inventing_a_row`
also checks selected observation columns and the first sampled join.
Run the serial and functional PBS controls for this case.

### Mixed stochastic slab translations

[9oj](reports/9oj/README.md) and [9ok](reports/9ok/README.md) both
use eight slots on one node. Reproduce them at the recorded solver
and driver commits with the [paired script](pbs/legacy_domains.pbs).
Set QUEUE to the suitable queue at submission time. Each also runs
the controlled motion and split cases in [9lm](reports/9lm/README.md).

```bash
args=REVISION=d5d933da38b0c3713030cffacfd572fee3aa4982,DIFFUSION=1
qsub -q "$QUEUE" -v "$args",DRIVER=8e2191b8cefc431c8d0b5488f3eb339cacba00c0 rust/pbs/legacy_domains.pbs
qsub -q "$QUEUE" -v "$args",DRIVER=5984721d718a263bf286d34ece3c63a44eeb36ff,SLAB_PAIR_ONLY=1 rust/pbs/legacy_domains.pbs
for stage in 9oj 9ok; do
    python3 -B rust/reports/$stage/check.py | diff -u rust/reports/$stage/summary.tsv - || break
done
```

Compare a given layout only with itself. The new-process cuts
resume on the original number of slabs. The [MPI guide](mpi/README.md#alternating-free-translations)
describes the collective order and state ownership.

### Mixed initial plane states

For [9ol](reports/9ol/queue.tsv) and its [two test builds](reports/9ol/ci/queue.tsv)
use solver `f82fa8765dcff04a05699d549862ba4b711bc0f4`.
Replay the [two 9om jobs](reports/9om/queue.tsv) with the listed
driver and original 316507. Request each PBS job with its recorded
script and variables on an available queue. In each output directory
compare `initial.tsv` with the named edit table and `steps.tsv` with
the corresponding history. For the stored results use

```sh
python3 -B rust/reports/9om/check.py | diff -u rust/reports/9om/summary.tsv -
```

Repeat [9on](reports/9on/queue.tsv) using the point worker driver
and [9oo](reports/9oo/queue.tsv) with the recorded two regional
jobs. Compare `multi_workers.tsv` directly. Compare each
`domain_initial.tsv` with its edit table and `initial_events.tsv`
with the corresponding events table. Recount the archived outputs
with

```sh
for d in rust/reports/9on rust/reports/9oo
do
    python3 -B "$d/check.py" | diff -u "$d/summary.tsv" -
done
```

### Declaration order of explicit plane products

Repeat [9op](reports/9op/queue.tsv) and the [two test builds](reports/9op/ci/queue.tsv)
using `b67fa0f22f0cb350035583ce077f7282a7bd7699`.
For [9oq](reports/9oq/queue.tsv) retain `PLANE_ORDER=1`, the two
edit values and original 316507. Use the same output mapping as
9om. Within each declaration compare the exact species table from
the original and Rust. Across declarations compare the named counts.
Validate the saved controls in order with

```sh
for d in rust/reports/9om rust/reports/9oq
do
    python3 -B "$d/check.py" | diff -u "$d/summary.tsv" -
done
```

### Legacy rigid slab steps

Use [9or](reports/9or/ci/queue.tsv) and the [9os](reports/9os/queue.tsv)
and [9ot](reports/9ot/queue.tsv) submissions. Select a current PBS
queue that fits the request and use the recorded scripts and variables.
Both motion jobs require `DIFFUSION=1,SLAB_RIGID=1`. The dimer case
adds `SLAB_PAIR_ONLY=1`. The driver selects the correct packet format
for the peer. Compare `motion.tsv` and `axes.tsv` directly. The original
routing summary in the PBS directory is archived as `paired.tsv`.
Verify the recorded trial paths and angular errors with

```sh
for d in rust/reports/9os rust/reports/9ot
do
    python3 -B "$d/check.py" | diff -u "$d/summary.tsv" -
done
```

### Eighth post-maintenance comparison

Use the [9oa commands](reports/9oa/README.md#reproduction) with the
original [protocol](reports/9oa/protocol.md) and the #383
[observer hashes](reports/9oa/driver_corrections.tsv). The one strict
change is expected on replay. [9ow](reports/9ow/README.md) verifies
the 504 distinct saved payloads and measures each intervening edit.
Keep the original signatures when using the later reference.

### Original one-owner MPI origins and state trials

Use the [9ov archive verification](reports/9ov/README.md),
[9ox per-particle recount](reports/9ox/README.md) and [9oy cross-layout
check](reports/9oy/README.md). All three consume Git records or fresh
builds. Keep the unavailable [9ou](reports/9ou/README.md) comparisons
separate. An imported origin, a deterministic continuation and a match
to the original MPI scheduler are three different checks.

### Independent point origins for P8–P10

[9oz](reports/9oz/README.md) exercises the startup agreement and
seed selection with a test transport. [9pc](reports/9pc/README.md)
checks the direct records and corresponding native states on a real
MPI node. Keep the 20 seed-sensitive and two final-step cases, 66
manifest suffixes and merged observables separate from the [9oy
deterministic references](reports/9oy/README.md).

### Two starting states and one planar product

[9pd](reports/9pd/README.md) validates restored labels against actual
edge visits. [9pe](reports/9pe/README.md) checks U to P and Q to P
on one or two aligned catalysts, including points starting at P.
Keep all 90 starts per edit, both file formats and the unmodified
original return path. Two alternatives from the same starting
state to the same final state still fail compilation.

### Parallel plane conversion from two separate origins

[9pf](reports/9pf/README.md) tests 60 starts with exact files after
two immediate edits and a worker change. [9pg](reports/9pg/README.md)
checks the same state graph with two independent spatial schedules.
Verify every particle against its declared state and compare the
eight merged output types on equivalent layouts.

### Point origins after turnover

[9ph](reports/9ph/README.md) checks the live count and allocation
cursor, including the no-survivor case. Repeat [9pk](reports/9pk/README.md)
to check all four models from both encodings at cuts 1, 3 and 6
and both manifest layouts. Keep the cursor and incoming counters
independent of the worker count.

### Dynamic dimers from serial origins

Follow [9pm](reports/9pm/README.md) to compare both serial encodings
before and after a layout change. Check the two historical weights in
the original history-3 file. At partial-5 verify both A–R and A–B
product counts and all four ID pairs. Use [9pn](reports/9pn/protocol.md)
for the extended original checkpoints.

### Stock dimers on regional workers

[9pn](reports/9pn/README.md) compares the 19 original cuts on one,
two and four ranks. Count an event only once per seed and step in
the direct trajectory. Check distance and weight at the input step,
the manifest split and the final step. Retain the complete checks
on the merged histogram, copy numbers and per-ID trajectories.

### Stateful point imports and competing free contacts

Use [9po](reports/9po/protocol.md) and [9pq](reports/9pq/protocol.md)
for #395. For the distributed matrix submit `rust/pbs/rank_state.pbs`
three times on an available MPI queue with `REVISION=fc3539e3fa0eabc65a77acdf68ec3af34c238f74`,
`DRIVER=9a6341631a8905d6cc788d756f604cf1ec2ed175` and `POINT_STATE`
set in turn to `contact`, `release` and `birth`. The [9pr replay](reports/9pr/README.md)
compares the original serial inputs and verifies the signed labels,
live IDs, turnover and pair membership independently. For new results
pass the report directory to `python3 -B rust/reports/9pr/check.py`.
The historical 218 entries in #396 require the explicit `--allow-bound`
option only for the 9pr audit. Use [9pp](reports/9pp/README.md) for
the separate release and focused test inventory check.

### Confirmed point votes and competing histories

Run [9ps](reports/9ps/protocol.md) on `ed665a8f44da4313f104408db85a6cefdc03a792`.
Compare the [nine tables](reports/9pt/README.md) and [stock origins](reports/9pu/README.md)
with the old results. [9pv](reports/9pv/README.md) archives counts
and timings separately. The full reader requires the original rank
directories. The paired recount in Git needs only the archived tables.

### Explicit plane cycles

Use solver `38b0d8aa5d751d37ea0938037992a4d51d69765d` with the PBS
settings in [9pw](reports/9pw/queue.tsv), [9px](reports/9px/queue.tsv),
[9py](reports/9py/queue.tsv) and [9pz](reports/9pz/queue.tsv).
The serial and spatial placement probes are specific to their own
streams. The offline checks use the saved tables only.

```bash
for stage in 9px 9py 9pz; do
    python3 -B "rust/reports/$stage/check.py" | diff -u "rust/reports/$stage/summary.tsv" - || exit 1
done
```

### Direct and indirect conversions to one product

[9qb](reports/9qb/README.md) counts label assignments with competing
routes. [9qc](reports/9qc/README.md) preserves the failing test.
[9qd](reports/9qd/README.md) measures the changed first-step pose and
[9qe](reports/9qe/README.md) keeps both positions. The 144 starts in
[9qf](reports/9qf/README.md) include second legs that did not fire.

```bash
python3 -B rust/reports/9qd/check.py | diff -u rust/reports/9qd/summary.tsv -
cmp rust/reports/9qd/two/coords.txt rust/reports/9qd/three/coords.txt
python3 -B rust/reports/9qf/check.py | diff -u rust/reports/9qf/summary.tsv -
```

[9qg](reports/9qg/README.md) uses the same label reconstruction
after restoring the spatial prefix to the step-five cut. Run
`python3 -B rust/reports/9qg/check.py | diff -u rust/reports/9qg/summary.tsv -`.

[9qh](reports/9qh/README.md) compares all five deterministic
outputs against 9qf. [9qi](reports/9qi/README.md) compares both
routes statistically with independent distributed streams.
[9qj](reports/9qj/README.md) uses the first 128 serial histories
to verify that reference.

### Rigid serial origins

[9qk](reports/9qk/README.md) and [9ql](reports/9ql/README.md)
include agreement on a failed rank-zero read. [9qm](reports/9qm/README.md)
compares MPI layouts, preserving [9qn](reports/9qn/README.md)
for the absolute coordinate calculation. The [ninth common
revision](reports/9pa/README.md) precedes these changes. Its
strict comparison retains the test count in #394.

```bash
for stage in 9qh 9qj 9qm
do
    python3 -B "rust/reports/$stage/check.py" | diff -u "rust/reports/$stage/summary.tsv" -
done
python3 -B rust/reports/9qn/check.py rust/reports/9qn/streams.zip | diff -u rust/reports/9qn/summary.tsv -
python3 -B rust/tools/round_priorities.py 9pa --check
```

### Import pending rigid batches on spatial owners

Use [9qo](reports/9qo/README.md) for stock cut selection and
[9qp](reports/9qp/README.md) for the independent path check.
[9qq](reports/9qq/README.md) retains both attempts under #399.
Recreate [9qr](reports/9qr/README.md) using the [recorded solver and driver](reports/9qr/queue.tsv)
with `REGION_ORIGINS=1,ORIGIN_EDITS=1` in `domain_assemblies.pbs`.
Run `python3 -B rust/reports/9qr/check.py | diff -u rust/reports/9qr/summary.tsv -`
to verify the imported writer, bond balances and component comparisons.

### Retired rigid IDs and compartment channels

Repeat [9qs](reports/9qs/queue.tsv) using its second row and
[9qt](reports/9qt/queue.tsv) using its sole row. Both use
`REGION_ORIGINS=1`. Choose `ORIGIN_TURNOVER=1` for v44 and RX1 or
`ORIGIN_PASSAGES=1` for native and TX1. Verify the archived tables
with `python3 -B rust/reports/9qs/check.py` and
`python3 -B rust/reports/9qt/check.py` against each `summary.tsv`.

### Distributed point imports with prior edits

On PBS repeat [9qu](reports/9qu/queue.tsv) for the writer tests.
For [9qv](reports/9qv/queue.tsv), submit `rust/pbs/rank_edits.pbs`
with the recorded `REVISION` and `DRIVER` for both `SPHERE=0`
and `SPHERE=1`. Verify the archived joins with

```bash
python3 -B rust/reports/9qv/check.py | diff -u rust/reports/9qv/summary.tsv -
```

### Point contact text exchange

[9qx](reports/9qx/README.md) adds fixed soluble contact
conversions to `--import-cpp` and `--export-cpp`. Supply the
matching `--cpp-rng` for a continuation. Use the archived
[import command parameters](reports/9qy/queue.tsv)
and [return parameters](reports/9qz/queue.tsv) with their
respective PBS scripts. The import uses the archived pairs.
The return also uses the five digest-checked programs from
317103. Keep the strict import exit of 1 with [#402](https://github.com/LifeWorks/GROOVE/issues/402).

```bash
python3 -B rust/reports/9qw/check.py | diff -u rust/reports/9qw/summary.tsv -
python3 -B rust/reports/9qy/check.py | diff -u rust/reports/9qy/summary.tsv -
python3 -B rust/reports/9qz/check.py | diff -u rust/reports/9qz/summary.tsv -
```

### Point contact source and immediate rate edits

[9rb](reports/9rb/README.md) checks the conversion writer at
`f001776cb83d168f297e482c5a096628725c0db6`. Submit `serial_ci.pbs`,
`functional.pbs`, `space.pbs`, `point_contact_exchange.pbs` and
`point_contact_return.pbs` with the same `REVISION` using the recorded
resource limits and current queue availability. [9re](reports/9re/README.md)
has the two byte comparisons. Keep the first exchange exit 1 under #402.
For the changed addition histories run
`python3 -B rust/reports/9rc/check.py | diff -u rust/reports/9rc/summary.tsv -`.

### Multiple point rates and mixed declarations

[9rf](reports/9rf/README.md) checks the stopped-state decisions in
[the two persisted formats](reports/9rf/refused.zip). [9rg](reports/9rg/README.md)
and [9ri](reports/9ri/README.md) retain the original mixed writers
and first reader differences. For the cross-product order replay
submit `rust/pbs/point_binding_order.pbs` with `REVISION` set to
`13c615e0fef8ec823041b3e134b0d48c033e1572` on PBS. Use the [9rk command](reports/9rk/README.md)
to compare the repaired results and the original 56 snapshots.
For the job ledger see the [9rj checks](reports/9rj/README.md).

### Mixed reader round trips

Use [9rm](reports/9rm/queue.tsv) to run the import checks on PBS at
`a6551356`. [9rn](reports/9rn/queue.tsv) selects the new reader driver
independently. Keep the original input archive and six measured
overlaps. Compare stored results from the repository root.

```bash
python3 -B rust/reports/9ri/check.py 9rm | diff -u rust/reports/9rm/summary.tsv -
python3 -B rust/reports/9rm/distances.py | diff -u rust/reports/9rm/refused.tsv -
python3 -B rust/reports/9rn/check.py | diff -u rust/reports/9rn/summary.tsv -
```

[9rn](reports/9rn/README.md) also checks every original 9ri row against
9rm. A successful return job alone does not imply exact trajectories
between independent runs.

### Free and contact point ordering

Use MIXED_CHANGES=1 with [the original writer](reports/9rq/queue.tsv),
[the point comparison](reports/9rs/queue.tsv) and [the original reader](reports/9rt/queue.tsv).
The earlier [strict controls](reports/9rr/README.md) preserve both failures.
Keep the actual solver and driver IDs in the respective ledgers. The
short commands below only compare the archived rows.

```bash
python3 -B rust/reports/9rp/check.py | diff -u rust/reports/9rp/summary.tsv -
python3 -B rust/reports/9rq/check.py | diff -u rust/reports/9rq/summary.tsv -
python3 -B rust/reports/9rr/check.py | diff -u rust/reports/9rr/summary.tsv -
python3 -B rust/reports/9rr/check.py 9rs | diff -u rust/reports/9rs/summary.tsv -
python3 -B rust/reports/9rs/distances.py | diff -u rust/reports/9rs/refused.tsv -
python3 -B rust/reports/9rt/check.py | diff -u rust/reports/9rt/summary.tsv -
```

### Shared labels on mixed contact and free changes

The shared and separate stock manifests, Rust counts, 640 imports and
original reader returns have independent checks. Keep the strict
nonzero result on the older unmarked files. Run the two archive checks
with `--archive` in PBS for the full stock payload. Use the saved
[submission commands](reports/9ry/queue.tsv) for the solver, and
[352472](reports/9sa/queue.tsv) for the original readers.

```bash
for s in 9rw 9sa; do
    python3 -B rust/reports/$s/check.py | diff -u rust/reports/$s/summary.tsv -
done
for s in 9rx 9ry; do
    python3 -B rust/reports/9rx/check.py "$s" | diff -u rust/reports/$s/summary.tsv -
done
```

For the paired MPI sessions see [9rz](reports/9rz/README.md).
Reconstruct changes to saved encounters with [9ru](reports/9ru/README.md)
and [9rv](reports/9rv/README.md). The [9sb protocol](reports/9sb/protocol.md)
also checks raw and normalized hashes against the original review.

### Tenth and eleventh post-maintenance comparisons

Use the [9qa replay](reports/9qa/README.md#reproduce) for the 835-table
result and its 34 reviewed changes. [9ra](reports/9ra/protocol.md)
includes the revised PMPI controls and 15 new tables. Use the comparable
[9sc](reports/9sc/README.md), [9sd](reports/9sd/README.md),
[9se](reports/9se/README.md) and [9sf](reports/9sf/README.md) controls
on the later declaration-order correction. Compare complete templates
immediately before and after each edit. Lifetime and matrix entries can
advance between edits while all reaction numbers remain fixed.

```bash
for s in 9sc 9se 9sf; do
    python3 -B rust/reports/$s/check.py | diff -u rust/reports/$s/summary.tsv -
done
python3 -B rust/tools/round_review.py 9ra --check
python3 -B rust/tools/round_selections.py 9ra rust/reports/9ra/inventory/352731.log.txt --rayon rust/reports/9ra/inventory/352735.log.txt | diff -u rust/reports/9ra/inventory/selected.tsv -
```

## Distributed point transitions and interleaved serial headers

The [9sg protocol](reports/9sg/protocol.md) uses the original box and
sphere decks, separate and shared declarations, the native and serial
writers, two workers on each of two ranks, and a restart onto four
ranks. The initial printed row for one shared contact and free label
is zero. Independent population changes retain the initial count.
The multi-label mixed examples first print after step zero. Matrices
include the initial frame. Submit `rust/pbs/rank_mixed.pbs` with
`REVISION=31d8bb8200e509cb2358fa64d3ee66d922b4bdc9`, `DRIVER=31d8bb8200e509cb2358fa64d3ee66d922b4bdc9`
and `MIXED_SHAPE=box` or `MIXED_SHAPE=sphere`. Keep the first two
measured runs and the observer correction separate.

Run `python3 -B rust/reports/9sh/check.py` for the independent header
comparison. It reads only Git evidence. PBS 354632 generated the
archive from the original and new return files.

## Point clocks on both sides of an addition

Use [9sn](reports/9sn/queue.tsv) and [9sp](reports/9sp/queue.tsv) for
the submissions on `31d8bb82`. For 9sp, submit
`rust/pbs/rank_clock_edits.pbs` with `REVISION=31d8bb8200e509cb2358fa64d3ee66d922b4bdc9`,
`DRIVER=005277d86036b5e433291d2a89d3a5f9d8cd9328` and `CLOCK_CASE=fixed`
or `CLOCK_CASE=child`. The latter specifies 3.5 nm. Keep the default-radius
failure in [9so](reports/9so/README.md).

```bash
python3 -B rust/reports/9sn/check.py
python3 -B rust/reports/9sp/check.py
```

## Unmarked stock point totals

Use the [9sq](reports/9sq/queue.tsv), [9sr](reports/9sr/queue.tsv)
and [9ss](reports/9ss/queue.tsv) scripts with their exact variables.
The control 355880 must return 1. For the positive runs use solver
`39a71a6460f9342e3e03c3cb5aa1941bd0661915`, the serial driver
`6b00efd76299153c5dcef5f5c47a5e9d8f8019cc` and the MPI driver
`5e29ecccd5f7cc6c4834c86e1d236b43827b60c3`. The two rank runs
use `MIXED_SHAPE=box` and `MIXED_SHAPE=sphere`.

```bash
python3 -B rust/reports/9sr/check.py | diff -u rust/reports/9sr/summary.tsv -
python3 -B rust/reports/9ss/check.py
```

### Centered lower-face point reactions

[9st](reports/9st/README.md) and [9su](reports/9su/README.md) store
the original input and paired cuts. Compare [9sw](reports/9sw/README.md)
and [9sy](reports/9sy/README.md) with [9tb](reports/9tb/README.md).
Recheck those small tables using the commands below. Exact exchange
and agreement with a separately running stock trajectory have separate
columns. The [9sz](reports/9sz/README.md) comparison preserves the
latter distinction for two explicit directions.

```sh
python3 -B rust/reports/9sw/check.py | diff -u rust/reports/9sw/summary.tsv -
python3 -B rust/reports/9sx/check.py
python3 -B rust/reports/9tb/verify.py
```

### Independent contact rates and added free changes

Use the [9td](reports/9td/README.md) controls for independent on-rate
replacements. [9tf](reports/9tf/README.md) verifies manifest restarts
through two rate files. [9tm](reports/9tm/README.md) adds stateful
C points to three planar configurations. Original diagnostic failures
remain in 9te, 9ti and 9tl.

```sh
python3 -B rust/reports/9tc/verify.py
python3 -B rust/reports/9td/verify.py
python3 -B rust/reports/9tf/verify.py
python3 -B rust/reports/9tm/verify.py
python3 -B rust/tools/round_priorities.py 9ra --check
python3 -B rust/tools/round_review.py 9ta --check
```

[9ra](reports/9ra/README.md) includes all seven changed decisions
and a complete Git replay. [9ta](reports/9ta/protocol.md) keeps them
as historical evidence and freezes the reviewed worker files.

### Entry probes and planar returns

Use [9tp](reports/9tp/queue.tsv) and [9tq](reports/9tq/queue.tsv)
to repeat the paired measurements on PBS. Keep solver, driver, model
and resource parameters and select the queue at submission. The
[9ts review](reports/9ts/review/queue.tsv) compares both rigid builds,
the 36 restart segments and all 108 timing summaries from Git.

```sh
python3 -B rust/reports/9ts/compare.py | diff -u rust/reports/9ts/review/compare.tsv -
```

[9tr](reports/9tr/queue.tsv) uses `rust/pbs/plane_cached.pbs` with
`FULL_RETURNS=1` and the same 316507 and 9fp inputs as 9jo. The default
retains the original incomplete table. Reproduce the 708-row control
using `rust/pbs/plane_order.pbs` on `0ca1dcf5`. See [9tr](reports/9tr/README.md)
for the complete query and trajectory checks. Do not count the cached
reader as an unmodified stock run.

### Mixed classes of point bonds

Retain `plane::mixed_input_guards` and
`plane::a_membrane_spectator_does_not_reclassify_a_bulk_homodimer`
together. [9tt](reports/9tt/README.md) covers both writers.
For multi-class MPI runs, compare `nerdss-data dimer-events --ranks N DIR`
to partner changes and to `nerdss-data changes --ranks N DIR` on
inputs with association logging. [9tx](reports/9tx/queue.tsv) pins
the script along with the simulator revision. See the
[segment records](reports/9tx/segments.tsv) for each physical start,
end, per-class event count and four output digests.

## Combined dimer classes and membrane additions

Choose a queue from the six preferred queues using current availability.
Use the archived [9tu inputs](reports/9tu/README.md) directly. Set
`queue` before running the following from the repository root.

```sh
rev=$(git rev-parse 2abb4b84^{commit})
driver=$(git rev-parse cb895366^{commit})
for classes in bm bp mp bmp
do
    qsub -q "$queue" -v "REVISION=$rev,DRIVER=$driver,CLASSES=$classes" rust/pbs/point_classes_exchange.pbs
done
python3 -B rust/reports/9tv/check.py | diff -u rust/reports/9tv/summary.tsv -
rev=$(git rev-parse 71b57887^{commit})
driver=$(git rev-parse f59763b5^{commit})
qsub -q "$queue" -v "REVISION=$rev,DRIVER=$driver" rust/pbs/domain_dimer_add.pbs
```

Compare `history.tsv`, `cuts.tsv` and `reports.tsv` in each new job
directory with the corresponding [9tv](reports/9tv/README.md) group.
For the last job compare `segments.tsv` with [9tz](reports/9tz/README.md).
The offline check above only reads archived decision tables.

## Contact release and dimer returns

From the repository root, select an available project queue before
each PBS submission. Keep the [original cases](reports/9ud/README.md)
fixed. The table reconciliation commands require only the saved TSVs.

```sh
rev=$(git rev-parse 68d35a3a^{commit})
qsub -q "$queue" -v "REVISION=$rev,FAST_RELEASE=1" rust/pbs/domain_dimer_add.pbs
rev=$(git rev-parse e3c3b949^{commit})
for direction in one zero back
do
    driver=$(git rev-parse 7a1bbe54^{commit})
    qsub -q "$queue" -v "REVISION=$rev,DRIVER=$driver,DIRECTION=$direction" rust/pbs/point_release_exchange.pbs
    driver=$(git rev-parse 37829241^{commit})
    qsub -q "$queue" -v "REVISION=$rev,DRIVER=$driver,DIRECTION=$direction" rust/pbs/point_release_return.pbs
done
for stage in 9ub 9ue 9uf
do
    python3 -B "rust/reports/$stage/check.py" | diff -u "rust/reports/$stage/summary.tsv" -
done
```

Compare `segments.tsv` to 9ub/fixed/fast.tsv. The exchange jobs
write `history.tsv`, `cuts.tsv` and `reports.tsv` under their job
directory. Compare all three with 9ue/fixed/$direction even on exit
1. Compare `return.tsv` to 9uf/$direction.tsv. Do not use the
heading attempts as baselines.

### Resident passages and independent rate edits

Reproduce the serial paths with [9ug](reports/9ug/queue.tsv),
[9uh](reports/9uh/queue.tsv) and [9uk](reports/9uk/queue.tsv).
The last job uses reference 316507 with #88. For changed owners see
[9ui](reports/9ui/queue.tsv) and [9ul](reports/9ul/queue.tsv).
Use the recorded script and variables with `qsub -q "$queue" -v "$variables" "$script"`
from the repository root, choosing an available queue at submission.
Keep the exact solver and driver revisions and the reference directory.
For a short check of the archived decisions run

```sh
python3 -B rust/reports/9ui/check.py | diff -u rust/reports/9ui/summary.tsv -
python3 -B rust/reports/9ul/check.py | diff -u rust/reports/9ul/summary.tsv -
```

### Twelfth common regression and worker ID replay

See [9ta](reports/9ta/README.md) for the two-node profiles and the
expected strict exit. Run the [9ut Git replay](reports/9ut/README.md)
separately to verify the three changed tables. For added bindings
use [9uo](reports/9uo/queue.tsv) and [9up](reports/9up/queue.tsv).
For both directions of the product-side control use the pinned
[9uq capture](reports/9uq/queue.tsv) followed by the [9ur run](reports/9ur/queue.tsv).
Check the stored paths without starting new simulations with

```sh
python3 -B rust/tools/round_priorities.py 9ta --check
python3 -B rust/reports/9um/check.py | diff -u rust/reports/9um/summary.tsv -
python3 -B rust/reports/9up/check.py | diff -u rust/reports/9up/summary.tsv -
python3 -B rust/reports/9ur/check.py | diff -u rust/reports/9ur/summary.tsv -
cmp rust/reports/9us/changes.tsv rust/reports/9ut/changes.tsv
```

### New rigid products on existing templates

For both volumes use the [9uv serial](reports/9uv/queue.tsv)
and [9uw owner](reports/9uw/queue.tsv) jobs first. Add `DELAY_AB=1`
with the later drivers from [9ux](reports/9ux/queue.tsv) and
[9uy](reports/9uy/queue.tsv) to exercise the new contact itself.
Retain the two reader revisions indicated by the scripts. The
[9ua protocol](reports/9ua/protocol.md) selects all eight jobs
at the same solver and driver revision.

```sh
python3 -B rust/reports/9uy/check.py | diff -u rust/reports/9uy/summary.tsv -
python3 -B rust/tools/round_review.py 9ua --check
python3 -B rust/tools/round_review.py 9ua --ledger --partial
```

## Binding additions during rigid creation and removal

For the serial paths, run the [AC and CB](reports/9vb/fixed/queue.tsv)
and [AB and CB](reports/9vd/queue.tsv) rows with their archived solver,
driver and variable lists. For the owner comparisons use the matching
[9vc](reports/9vc/fixed/queue.tsv) and [9ve](reports/9ve/queue.tsv)
jobs. Select a queue at submission time. Follow the [serial](reports/9vb/protocol.md)
and [distributed](reports/9vc/protocol.md) protocols.

```sh
python3 -B rust/reports/9ve/check.py | diff -u rust/reports/9ve/summary.tsv -
```

## Point binding products with unchanged templates

Use the [9vg jobs](reports/9vg/queue.tsv) for the mixed and planar
case, [9vh jobs](reports/9vh/queue.tsv) for the C++ returns and
[9vi jobs](reports/9vi/queue.tsv) for concurrent turnover. Replay
each row's script and variables on PBS after checking current loads.
The compact checker compares identical time windows across owners
and verifies the two template ID ranges.

```sh
python3 -B rust/reports/9vi/check.py | diff -u rust/reports/9vi/summary.tsv -
```

### Axial activation and single-step return

Run `python3 -B rust/reports/9vo/check.py` to verify the saved
[9vk](reports/9vk/README.md) and [9vl](reports/9vl/README.md)
comparisons and the 42 one-step controls. Use each directory's
`queue.tsv` for the original solver, driver, arguments and PBS file.
For a self-contained [replay](reports/9vo/README.md) choose an idle
queue from the six preferred queues and run from the repository root.

```sh
mkdir -p target/pbs-logs
rev=$(git rev-parse 4f27666d^{commit})
driver=$(git rev-parse aa961060^{commit})
qsub -o target/pbs-logs/ -q "${QUEUE:?choose an available queue}" -v "REVISION=$rev,DRIVER=$driver,REPLAY=1" rust/pbs/resident_track_review.pbs
```

The new job must match all input digests, frames and one-step
controls in [9vn](reports/9vn/README.md). Retain the strict
six return differences when evaluating the parent runs.

### Resident point conversions and recovery

Run `python3 -B rust/reports/9vv/check.py` for both the initial
and corrected comparisons. The small tables check 32 histories
in two geometries, 352 segments and 224 serial cuts with 1,536
suffix frames per revision. Use [9vq/stage](reports/9vq/stage/queue.tsv)
and [9vv](reports/9vv/queue.tsv) for the two owner jobs, and
[9vr](reports/9vr/queue.tsv) and [9vu](reports/9vu/queue.tsv) for
the original reader. Reproduce the corrected bulk return on PBS
from the repository root with

```sh
mkdir -p target/pbs-logs
rev=$(git rev-parse 5137d8e6^{commit})
driver=$(git rev-parse 7d9bda97^{commit})
qsub -o target/pbs-logs/ -q "${QUEUE:?choose an available queue}" -v "REVISION=$rev,DRIVER=$driver,PLANE=0" rust/pbs/resident_contact_return.pbs
```

Use `PLANE=1` for the other geometry. Preserve exit 1 if exactly the
four known #449 differences recur. The original reader comes from
job 317103. [9vs](reports/9vs/README.md) saves all first differences,
including the unmodified inputs before each step.

### Point contacts with marked writers

Use the [9vz queue](reports/9vz/queue.tsv) for a run with
`MARKED=1`. From the repository root run
`python3 -B rust/reports/9vz/check.py` to replay the positive
tables. For the wrong-stage diagnostic see
`point_contact_text_selects_its_writer_before_scatter` and the
two negative MPI checks per input in `resident_contacts.py`.

## 0.5.0 candidate jobs

Submit from a checkout at the fixed build revision with
`REVISION` set to its full SHA on every job. Use the per-job output
rules and check the six queues before each batch. Every path below
is relative to `rust/pbs`. Keep the five builder job IDs including
the server suffix. The check and command jobs run alongside the builders.

| Job | Driver | Additional PBS variables |
|---|---|---|
| Serial | `package.pbs` | `INCLUDE_MPI=0` |
| Open MPI 4 | `package.pbs` | `INCLUDE_MPI=1,GROOVE_OPENMPI=4` |
| Open MPI 5 | `package.pbs` | `INCLUDE_MPI=1,GROOVE_OPENMPI=5` |
| Offline parallel source | `thread_package.pbs` | `GROOVE_OPENMPI=5` |
| Python wheel and corresponding source | `io05_python_package.pbs` | Prepared local dependencies as above, omit `WHEEL_PROBE` |
| Current and old entry points | `groove_commands.pbs` | None |
| Clean serial tests and installation | `release_check.pbs` | None |
| Private [assembly](pbs/io05_collect.pbs) | `io05_collect.pbs` | `SERIAL_JOB`, `OMPI4_JOB`, `OMPI5_JOB`, `PARALLEL_JOB` and `WHEEL_JOB` from the five builders |
| [Independent readback](pbs/io05_accept.pbs) | `io05_accept.pbs` | `COLLECTION_JOB` for the assembly, `PREVIOUS` for an extracted 0.4.1 prefix if outside its original location |
| Parallel study | `study_check.pbs` | `BUILD_REVISION` equal to `REVISION`, `ARCHIVES` and `RAYON_PREFIX` pointing to the assembly's absolute `packages` and `rayon` directories |

The collector requires successful builders with matching revisions. Test
the two last jobs after it completes. Use `X11_LIB`, `OVITO_ROOT` and
`PYMOL_ROOT` to relocate the three optional display environments. All
original job directories, including nonzero results, must remain available.
A repeated diagnosis does not count as another accepted regression.
