# GROOVE

GROOVE is a Rust simulator for structure-resolved reaction–diffusion models.
It reads NERDSS `.inp` and `.mol` files, moves molecules through space, and
records reactions, trajectories and restart checkpoints. Use `groove` to
run a simulation and `nerdss-data` to read the results.

**[Download v0.4.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.1)** ·
[Installation and first run](docs/getting-started.md) ·
[Kodiak PBS example](docs/kodiak.md) ·
[Documentation](docs/README.md) ·
[Release notes](rust/releases/v0.4.1.md) ·
[SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.1/SHA256SUMS)

**New in v0.4.1** · [Run a reproducible study](docs/studies.md)
with `groove-study`, included in all three CPU packages. Preserve a model
and seed, resume from a successful checkpoint across PBS jobs and join
the resulting count tables. The driver is optional and uses Python 3.9+
on Linux. The native programs run without Python.

## Build and run

For Linux x86-64, [verify and unpack a release](docs/getting-started.md#choose-a-package)
to skip compilation. From the extracted directory, set `bin="$PWD/bin"` and
`model="$PWD/example"`, then run the second block below.

To build from a checkout, start at the repository root with Rust and Cargo
on your path. The serial build works offline without external crates or MPI.
On Kodiak, use [PBS](docs/kodiak.md) for builds and simulations.

```bash
cargo build --release --locked --offline --bins --target-dir target
bin="$PWD/target/release"
model="$PWD/rust/tests/fixtures/pair"
```

This short example places two molecules at contact. It uses a fixed seed
and stops at step 10. The new temporary directory keeps the example
separate from prior runs.

```bash
work=$(mktemp -d "${TMPDIR:-/tmp}/groove.XXXXXXXX")
"$bin/groove" -f "$model/short.inp" --check
"$bin/groove" -f "$model/short.inp" -c "$model/contact.txt" \
  -s 123 --until 10 --out "$work/full"
"$bin/nerdss-data" counts "$work/full/copy_numbers_time.dat"
echo "Example output in $work/full"
```

Expect `last iteration 10` and **11 observations** including time zero.
The last column counts bound pairs. The [restart walkthrough](docs/getting-started.md#resume-and-compare)
runs the same example in two segments and compares the final checkpoint and
joined counts with this uninterrupted run. Use persistent storage for research data.

## Choose a runner

| Goal | Command | Where to get it |
|---|---|---|
| Check a model or establish a serial reference | `groove` | [Serial package](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.1/groove-d6493a2a1a0c-x86_64-unknown-linux-gnu.tar.gz) or either MPI package |
| Use threads on one host | `groove-rayon` | [Build the standalone Rayon runner](rust/rayon/README.md) |
| Use MPI processes | `groove-mpi` | [Open MPI 5 package](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.1/groove-d6493a2a1a0c-x86_64-unknown-linux-gnu-ompi5.tar.gz) or [Open MPI 4 package](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.1/groove-d6493a2a1a0c-x86_64-unknown-linux-gnu-ompi4.tar.gz) |
| Run a thread pool per MPI rank | `groove-hybrid` | Either MPI package. [Size the allocation](rust/MPI_TUNING_GUIDE.md#selecting-a-layout) for ranks × workers. |
| Read counts, join segments or extract a frame | `nerdss-data` | All binary packages. See [analysis commands](rust/DOWNSTREAM.md). |

The default MPI commands use **rsmpi**. Clean Kodiak jobs select **Open MPI
5.0.8**. Match the runtime to the package on every node. Both MPI packages
also include the direct `-native` runners. For MPICH or an offline build,
use the [vendored source](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.1/groove-parallel-d6493a2a1a0c.tar.gz)
and [installation guide](rust/RSMPI_INSTALLATION.md).

Choose the execution mode before comparing times. Deterministic runs follow
the serial random sequence. [Distributed runs](rust/mpi/README.md#opt-in-distributed-point-runs)
use separate random streams, rank-local output and sharded checkpoints.
See the [tuning guide](rust/MPI_TUNING_GUIDE.md) for measured examples.

## NERDSS and ioNERDSS

GROOVE runs [supported NERDSS simulations](rust/FEATURE_PARITY_AUDIT.md)
from existing model files. Verify unfamiliar combinations of reactions,
membranes, restart formats and parallel modes against the
[compatibility guide](rust/COMPATIBILITY.md#differences-that-affect-interpretation).

For structure preparation and interactive analysis, keep
[ioNERDSS](https://github.com/JohnsonBiophysicsLab/ionerdss) in your workflow.
It offers [coarse-graining from atomic structures](https://johnsonbiophysicslab.github.io/NERDSS/get_mol_from_PDB.html)
and additional modeling and visualization tools. Check exported inputs with
`groove -f model.inp --check` and compare a short run before scaling up.
The [Python launch example](rust/IONERDSS.md#use-the-python-launcher-with-groove)
uses `groove` as the executable for a fresh serial run.

**Development branch** · [Native analysis](rust/IONERDSS.md) adds
`nerdss-data transitions`, `lifetimes` and `sizes` to the
[existing reader](rust/DOWNSTREAM.md). The v0.4.1 downloads predate these
three commands. The [coverage table](rust/IONERDSS.md#scope-by-public-entry-point)
lists the ioNERDSS workflows that still need Python.

## Bringing an existing model

- Check [supported reactions, geometries and limitations](rust/COMPATIBILITY.md#choosing-a-workflow).
  The [input register](rust/reports/9va/inputs.tsv) lists examples that require extra files or options.
- For the [NERDSS 1.4 profile](rust/README.md#try-the-14-profile), pass `--nerdss-1.4`
  on the first run and every continuation. The original profile remains the default.
- Keep the original model, edits and matching random state for [C++ restarts](rust/SERIAL_EXCHANGE.md).
  For a GROOVE serial checkpoint use `-r DIR/restart.rsdat`.
- `nerdss-rs` remains a serial alias. Historical `nerdss-rs-mpi` and `nerdss-rs-hybrid`
  select the direct adapter. See the [command map](rust/MPI_COMPATIBILITY.md#command-names).

## Evidence and maintenance

Read the [v0.4.1 release checks](rust/reports/release-041/README.md),
[study checks](rust/reports/workflow/README.md),
[correctness results](rust/reports/9agw/README.md),
[scaling measurements](rust/PARALLEL_SCALING_REPORT.md) and
[0.4.0 verification](rust/reports/9ahb/README.md).
The [documentation index](docs/README.md) links earlier releases, validation
procedures and the [feature audit](rust/FEATURE_PARITY_AUDIT.md).

[Report a problem](https://github.com/LifeWorks/GROOVE/issues/new) with the
version, input, command, seed, expected result and observed behavior.
Include any restart history, MPI version, rank count and thread count.

GROOVE builds on [NERDSS](https://github.com/JohnsonBiophysicsLab/NERDSS)
from the Johnson Lab at Johns Hopkins University. The original C++ solver is
[archived separately](docs/legacy-cpp.md). See the [license](LICENSE).
