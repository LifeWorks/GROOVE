<p align="center">
  <img src="docs/nerdss_banner_export.svg" alt="NERDSS" width="100%">
</p>

# GROOVE

GROOVE runs structure-resolved reaction–diffusion simulations using NERDSS
models. NERDSS originated in the Johnson Lab at Johns Hopkins University.

**[Download GROOVE v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0)** for Linux x86-64. Choose [serial](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/groove-9d047caa4739-x86_64-unknown-linux-gnu.tar.gz), [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/groove-9d047caa4739-x86_64-unknown-linux-gnu-ompi5.tar.gz), [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/groove-9d047caa4739-x86_64-unknown-linux-gnu-ompi4.tar.gz) or the [offline parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/groove-parallel-9d047caa4739.tar.gz). See the [checksums](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/SHA256SUMS) and [release notes](rust/releases/v0.4.0.md) for verification and a short example.

Use `groove` for simulations and `nerdss-data` for analysis. The previous `nerdss-rs` command still works. The [command table](rust/MPI_COMPATIBILITY.md#command-names) maps existing scripts to their original adapters.

The default MPI commands use [rsmpi](rust/RSMPI_INSTALLATION.md). A clean Kodiak job selects Open MPI 5.0.8. Match the [Open MPI installation](rust/MPI_COMPATIBILITY.md) to your archive on every node. Each MPI archive includes both the default and direct adapters. MPICH requires its own build from source.

The [performance report](rust/PERFORMANCE_OPTIMIZATION_REPORT.md) covers three search and communication changes. See [scaling and timings](rust/PARALLEL_SCALING_REPORT.md) and the [tuning guide](rust/MPI_TUNING_GUIDE.md) to choose serial, Rayon, MPI or hybrid execution. The [backend decision](rust/MPI_BACKEND_DECISION.md) explains the new defaults and measured tradeoffs.

The original C++ engine and its build files are archived at [legacy-cpp-final](https://github.com/LifeWorks/GROOVE/tree/legacy-cpp-final). The [reproduction guide](docs/legacy-cpp.md) explains how to recover the exact source used for historical comparisons.

GROOVE 0.3.0 reduces CPU time for contact searches, reactions and diffusion.
On three [single-core workloads](rust/reports/9agj/README.md) the optimized
solver took 45.63%, 44.57% and 68.58% less time than 0.2.0 for planar,
sphere and catalyst simulations, respectively. See the [migration audit](rust/FEATURE_PARITY_AUDIT.md)
for model restrictions, historical restarts and differences from C++.

GROOVE retains the opt-in profile for
[NERDSS 1.4 at 64827a11](https://github.com/JohnsonBiophysicsLab/NERDSS/tree/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41).
Use `--nerdss-1.4` for a new run and for each native restart from that
run. Keep your original options for older simulations. See the
[short example](rust/README.md#try-the-14-profile), [supported behavior](rust/UPSTREAM_COMPATIBILITY.md),
[acceptance report](rust/FINAL_ACCEPTANCE_REPORT.md) and [upstream review procedure](rust/UPSTREAM.md).

## Build and run

Install Rust and Cargo. The serial workspace builds offline with no
external crates, C++ compiler, GSL or MPI. Run these commands from the
repository root on a development machine. On Kodiak, use PBS for builds,
parallel execution and substantial calculations. See the [cluster
instructions](rust/TESTING.md#queue-selection).

```bash
cargo build --release --locked --offline --bins --target-dir target
```

This builds `target/release/groove` and `target/release/nerdss-data`.
The compatibility entry point `target/release/nerdss-rs` runs the same simulation code.
For a user installation, copy `groove` and `nerdss-data` to a directory on
your `PATH`. Include `nerdss-rs` if you run older scripts. The example below uses the binaries in the checkout.

The example input requests 20 million iterations. Keep the limits below
for a short trial. Use a new output directory for each segment.

```bash
bin=target/release
input=sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp
work=$(mktemp -d target/nerdss.XXXXXX)
"$bin/groove" -f "$input" --check
"$bin/groove" -f "$input" -s 123 --until 17 --out "$work/first"
"$bin/groove" -f "$input" -r "$work/first/restart.rsdat" --until 39 --out "$work/second"
"$bin/nerdss-data" counts "$work/second/copy_numbers_time.dat"
```

The second segment resumes from the first segment's native checkpoint.
Keep both output directories. The [joined counts](rust/DOWNSTREAM.md#joining-consecutive-restart-segments)
include the extra observation at step 17 even though this model normally
writes every 500 steps. See the [Rust guide](rust/README.md#quick-start)
to compare a resumed run with a continuous one. Check the
[input register](rust/reports/9va/inputs.tsv) for examples that need
additional files, options or model corrections.

## Choose a runner

The [command migration table](rust/MPI_COMPATIBILITY.md#command-names) maps previous names to their original adapters. For an MPI installation in a PBS allocation with a prepared Cargo cache or the offline source, start at the source root.

```bash
source rust/mpi/openmpi.sh
bash rust/mpi/install.sh "$PWD/target/pbs/${PBS_JOBID:?}/install"
```

This builds `groove-mpi` and `groove-hybrid`. Set `GROOVE_MPI_BACKEND=both` for both adapter pairs. See [MPI setup](rust/MPI_COMPATIBILITY.md) for runtime matching, Bash and Fish.

| Use case | Guide |
|---|---|
| Serial simulation, input checks and restarts | [Rust guide](rust/README.md) |
| Shared-memory execution, `groove-rayon` | [Rayon](rust/rayon/README.md) |
| MPI, `groove-mpi` | [rsmpi with Open MPI or MPICH](rust/rsmpi/README.md) |
| Direct fallback, `groove-mpi-native` | [Open MPI 4 and 5](rust/mpi/README.md) |
| Threads within each MPI rank, `groove-hybrid` or `groove-hybrid-native` | [MPI with Rayon](rust/hybrid/README.md) |
| Combining output segments and analyzing trajectories | [Data tools](rust/DOWNSTREAM.md) |

Use deterministic execution when comparing with the serial random
sequence. The [opt-in distributed mode](rust/mpi/README.md#opt-in-distributed-point-runs)
uses independent streams and sharded checkpoints on supported models.
Check the [compatibility notes](rust/COMPATIBILITY.md) for model limits
and the [serial](rust/SERIAL_EXCHANGE.md) and [MPI](rust/mpi/LEGACY_ENTRY.md)
guides before importing historical files.

## Evidence and maintenance

- For 0.4.0 see the [package verification](rust/reports/9ahb/README.md), [correctness checks](rust/reports/9agw/README.md) and [parallel performance data](rust/reports/9agv/README.md).
- For [0.3.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) see the [package checks](rust/reports/9agq/README.md) and [MPI comparison](rust/MPI_BENCHMARK_REPORT.md).
- For 0.3.0 see the [package checks](rust/reports/9agk/README.md),
  [functional results](rust/reports/9agi/README.md) and
  [single-core measurements](rust/reports/9agj/README.md).
- For 0.2.0 see the [package checks](rust/reports/9adx/README.md),
  [compatibility results](rust/reports/9adw/README.md) and
  [single-core measurements](rust/reports/9adz/README.md).
- The [0.1.0 maintenance report](rust/POST_REWRITE_REPORT.md) covers the
  [earlier packages](rust/reports/9ack/README.md), updated
  [CPU performance](rust/reports/9ach/README.md), [MPI comparison](rust/reports/9aci/README.md)
  and [GPU evaluation](rust/reports/9acj/README.md). The GPU prototype is
  separate from the packaged runners.
- The [acceptance report](rust/FINAL_ACCEPTANCE_REPORT.md) records the
  tested revision, speed comparisons, differences and known limitations.
  The [feature audit](rust/FEATURE_PARITY_AUDIT.md) maps these to the code.
- The [validation guide](rust/TESTING.md) explains how to reproduce checks.
  The [issue audit](rust/ISSUE_RESOLUTION_AUDIT.md) tracks verified fixes
  and the separate decision to retire legacy work.
- Report Rust problems with the revision, model, seed, runner, expected
  and observed results, and any restart history. Include rank and thread
  counts for parallel runs. Use the [license](LICENSE) supplied here.
- For external visualization, see [ioNERDSS](https://github.com/JohnsonBiophysicsLab/ionerdss).
  The original [NERDSS server](https://nerdssdemo.org/) and
  [upstream releases](https://github.com/JohnsonBiophysicsLab/NERDSS/releases)
  are separate from this repository's Rust builds.
