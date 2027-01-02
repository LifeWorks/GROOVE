# GROOVE documentation

**[Download GROOVE 1.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0)** · [Make a first project](first-project.md) · [Compatibility and backups](compatibility-policy.md) · [Citation](citing.md)

[Experiment tutorial](experiments-tutorial.md) · [Reference](experiments.md) · [Review saved columns](experiment-review.md) · [Notebook](examples/experiment-review.ipynb)

## GROOVE Studio

Studio is the name for the modeling, analysis and visualization tools
included in [GROOVE 1.2.0](../rust/releases/v1.2.0.md). Use the
[Linux desktop walkthrough](studio-tutorial.md) for point-and-click work
or [the first simulation](getting-started.md) for terminal use.

- **Command line** · The serial package includes `groove model`,
  `groove analyze` and `groove plot`. Start with [the replay example](cli-reference.md#a-short-reproducible-run).
- **Python and Jupyter** · Install the [optional wheel](python-installation.md)
  and use `import groove`. The [notebook](examples/analysis.ipynb) works
  with saved data.
- **Native desktop** · [Install Studio](studio-installation.md) and
  [walk through editing, running, restarting and plotting](studio-tutorial.md).
  [Inspect a template and move an editable model](studio-model-projects.md).
  [Inspect recorded 3D frames](studio-trajectory.md) without external packages.
  [Choose a window](studio.md) for Qt playback or the Tk generator.
- **Migration** · [Inspect scripts and notebooks](migration-tool.md)
  before switching environments. The input files stay untouched.

Studio uses the same commands and files as the rest of GROOVE. Existing
ioNERDSS users can follow the [migration guide](migrating-from-ionerdss.md)
to identify any optional upstream dependencies.

| Task | Guide |
|---|---|
| Choose an installer or diagnose a missing tool | [Platform support](platform-support.md) · [Troubleshooting](troubleshooting.md) |
| Inspect a deck or change an input | [Modeling](modeling.md) · [Unified command line](cli-reference.md) |
| Run independent jobs or continue each stream | [Reproducibility](reproducibility.md) · [Batch PBS template](examples/batch.pbs) |
| Distinguish rank tables, restarts and replicates | [Analysis](analysis.md) · [Visualize the results](visualization.md) |
| Try a complete example | [Bash and Fish](examples/workflow.sh) · [Python](examples/replay.py) · [Jupyter](examples/analysis.ipynb) |
| Install a private Python environment | [Offline installation](python-installation.md) · [API](python-api.md) |
| Keep existing scripts working | [Command migration](cli-migration.md) · [Moving from ioNERDSS](migrating-from-ionerdss.md) |
| Move a model | [Desktop, shell and Python example](studio-model-projects.md) · [Project settings](studio-projects.md) |
| Check 0.8.0 | [Trajectory example](studio-trajectory.md) · [Recorded evidence](../rust/reports/studio08/) |
| Check 0.7.0 | [Native desktop evidence](../rust/NATIVE_STUDIO_WORKFLOW_REPORT.md) · [Platforms](platform-support.md) |
| Check 0.6.0 | [Studio workflows](../rust/STUDIO_INDEPENDENCE_REPORT.md) · [Platform checks](../rust/PYTHON_WHEEL_VALIDATION.md) |
| Check 0.5.0 | [0.5.0 notes](../rust/releases/v0.5.0.md) · [Acceptance](../rust/IONERDSS_FINAL_ACCEPTANCE_REPORT.md) · [Matrix](../rust/IONERDSS_FEATURE_MATRIX.tsv) · [Analysis comparison](../rust/IONERDSS_PERFORMANCE_REPORT.md) |

[Project home](../README.md) · [Package selection](getting-started.md#choose-a-package) · [1.2.0 notes](../rust/releases/v1.2.0.md)

New to GROOVE? [Run the two-molecule example](getting-started.md) and
verify that a checkpoint reproduces the uninterrupted result. On Kodiak,
use [the PBS walkthrough](kodiak.md) to continue a serial simulation with MPI.

## Set up a simulation

| Task | Start here |
|---|---|
| Install a binary, build from source or troubleshoot the example | [Getting started](getting-started.md) |
| Preserve inputs, commands and checkpoints | [Study driver](studies.md) · [PBS segment template](examples/study.pbs) |
| Look up flags or validate a model | [Command reference](../rust/README.md#quick-start) · [Inputs and computation](../rust/README.md#input-and-computation) |
| Check supported reactions, geometry and output | [Workflow guide](../rust/COMPATIBILITY.md#choosing-a-workflow) · [Limits and differences](../rust/COMPATIBILITY.md#differences-that-affect-interpretation) |
| Find a working example | [Sample inputs](../sample_inputs/) · [Validation suite](../sample_inputs/VALIDATE_SUITE/) · [Input requirements](../rust/reports/9va/inputs.tsv) |
| Use the opt-in NERDSS 1.4 profile | [Short run](../rust/README.md#try-the-14-profile) · [Supported behavior](../rust/UPSTREAM_COMPATIBILITY.md) |

## Continue and analyze

| Task | Guide |
|---|---|
| Resume a GROOVE run | [Compare segments](getting-started.md#resume-and-compare) · [Files and restart behavior](../rust/README.md#files-and-restart-behavior) |
| Change a schedule or reaction rate | [Output schedule](../rust/README.md#change-a-native-restart-schedule) · [Point pairs](../rust/README.md#change-reversible-point-pair-rates-on-restart) · [Rigid bodies](../rust/README.md#change-soluble-rigid-body-rates-on-restart) |
| Import an earlier C++ run | [Serial exchange](../rust/SERIAL_EXCHANGE.md) · [MPI archives](../rust/mpi/LEGACY_ENTRY.md) · [Checkpoint versions](../rust/CHECKPOINT_MATRIX.md) |
| Read time series and trajectories | [Data reader](../rust/DOWNSTREAM.md#rust-data-reader) · [Join segments](../rust/DOWNSTREAM.md#joining-consecutive-restart-segments) · [Convert a frame to PDB](../rust/DOWNSTREAM.md#converting-a-trajectory-frame-to-pdb) |
| Calculate sizes, lifetimes and transition statistics from a source build | [Rust reader](../rust/IONERDSS.md#use-the-rust-commands) · [Python launch example](../rust/IONERDSS.md#use-the-python-launcher-with-groove) |
| Read distributed data | [Spatial output](../rust/DOWNSTREAM.md#files-from-spatial-owners) · [Load a sharded restart](../rust/mpi/README.md#distributed-checkpoints-output-and-load-balancing) |

## Choose an execution mode

Start with a serial reference. For deterministic execution, preserve the
input, seed, profile and output schedule when comparing runs. Distributed
models use separate random streams and require physical and statistical checks.

- [Runner names and aliases](../rust/MPI_COMPATIBILITY.md#command-names) · [Resource selection](../rust/MPI_TUNING_GUIDE.md) · [Scaling results](../rust/PARALLEL_SCALING_REPORT.md)
- [Rayon](../rust/rayon/README.md) · [MPI with rsmpi](../rust/rsmpi/README.md) · [MPI with Rayon](../rust/hybrid/README.md) · [MPI modes and direct fallback](../rust/mpi/README.md)
- [MPI installation](../rust/RSMPI_INSTALLATION.md) · [Backend decision](../rust/MPI_BACKEND_DECISION.md) · [Transport and runtime compatibility](../rust/MPI_COMPATIBILITY.md)

## Develop and reproduce results

See the [verification guide](../rust/TESTING.md), [PBS logging](../rust/pbs/README.md),
[feature audit](../rust/FEATURE_PARITY_AUDIT.md), [issue ledger](../rust/ISSUE_RESOLUTION_AUDIT.md)
and [NERDSS tracking procedure](../rust/UPSTREAM.md).

| Release | Evidence |
|---|---|
| [1.2.0](../rust/releases/v1.2.0.md) | [Distribution record](../rust/reports/release-120/) · [Read-only review](experiment-review.md) · [Qualification](../rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md) |
| [1.1.0](../rust/releases/v1.1.0.md) | [Parameter studies](experiments.md) · [Acceptance](../rust/EXPERIMENTS_ACCEPTANCE.md) |
| [1.0.0](../rust/releases/v1.0.0.md) | [First project](first-project.md) · [Acceptance report](../rust/STABLE_RELEASE_ACCEPTANCE.md) · [Release checks](../rust/reports/release-100/) |
| [0.9.0](../rust/releases/v0.9.0.md) | [Model projects](studio-model-projects.md) · [Validation jobs](../rust/reports/studio09/jobs/index.tsv) |
| [0.8.0](../rust/releases/v0.8.0.md) | [Native 3D workflow](studio-trajectory.md) · [Acceptance report](../rust/NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) |
| [0.7.0](../rust/releases/v0.7.0.md) | [Native desktop acceptance](../rust/NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) · [Package records](../rust/reports/studio07/handoff/) · [Measurements](../rust/NATIVE_STUDIO_PERFORMANCE_REPORT.md) |
| [0.6.0](../rust/releases/v0.6.0.md) | [Studio independence](../rust/STUDIO_FINAL_ACCEPTANCE_REPORT.md) · [Release checks](../rust/reports/release-060/) |
| [0.5.0](../rust/releases/v0.5.0.md) | [Integrated workflows](../rust/IONERDSS_FINAL_ACCEPTANCE_REPORT.md) · [Release checks](../rust/reports/io05/delivery/README.md) · [Benchmarks](../rust/IONERDSS_PERFORMANCE_REPORT.md) |
| [0.4.1](../rust/releases/v0.4.1.md) | [Release checks](../rust/reports/release-041/README.md) · [Study guide](studies.md) · [Command and workflow evidence](../rust/reports/workflow/README.md) |
| [0.4.0](../rust/releases/v0.4.0.md) | [Packages](../rust/reports/9ahb/README.md) · [Correctness](../rust/reports/9agw/README.md) · [Performance](../rust/PERFORMANCE_OPTIMIZATION_REPORT.md) · [Raw measurements](../rust/reports/9agv/README.md) |
| [0.3.1](../rust/releases/v0.3.1.md) | [Packages](../rust/reports/9agq/README.md) · [Open MPI 4 and 5](../rust/MPI_BENCHMARK_REPORT.md) |
| [0.3.0](../rust/releases/v0.3.0.md) | [Packages](../rust/reports/9agk/README.md) · [Functional checks](../rust/reports/9agi/README.md) · [Single-core measurements](../rust/reports/9agj/README.md) |
| [0.2.0](../rust/releases/v0.2.0.md) | [Packages](../rust/reports/9adx/README.md) · [Compatibility](../rust/reports/9adw/README.md) · [CPU measurements](../rust/reports/9adz/README.md) |
| [0.1.0](../rust/POST_REWRITE_REPORT.md) | [Rewrite acceptance](../rust/FINAL_ACCEPTANCE_REPORT.md) · [Packages](../rust/reports/9ack/README.md) · [GPU feasibility study](../rust/reports/9acj/README.md) |

The original NERDSS manuals, generated API pages and C++ build notes in
this directory describe the historical implementation. See [archived C++ sources](legacy-cpp.md)
to reproduce those builds. For upstream development and external analysis,
visit [NERDSS](https://github.com/JohnsonBiophysicsLab/NERDSS) and
[ioNERDSS](https://github.com/JohnsonBiophysicsLab/ionerdss).
