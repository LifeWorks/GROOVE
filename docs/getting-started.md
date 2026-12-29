# Install GROOVE and verify a restart

For GROOVE 0.5.0, the serial archive includes the native
[GROOVE Studio tools](README.md#groove-studio). Add the optional
[Python package](python-installation.md) for Jupyter or the desktop.
The [CLI walkthrough](cli-reference.md) uses the bundled replay example.

[Documentation](README.md) · [Kodiak and PBS](kodiak.md) · [Model reference](../rust/README.md#input-and-computation)

This walkthrough uses two molecules, seed 123 and ten simulation steps.
You will run the model once without interruption and once with a checkpoint
at step 3. Both runs should finish with identical checkpoints and counts.

Use Bash on a development machine. On Kodiak, prepare and run the example
in a [PBS allocation](kodiak.md). If you already ran the [README example](../README.md#build-and-run),
keep that shell open and skip to [Resume and compare](#resume-and-compare).

## Choose a package

The [v0.5.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.5.0)
provides Linux x86-64 binaries. Start with the serial archive if you only
need to check a model, run one process or read output.

| Download | Contents and prerequisites |
|---|---|
| [Serial](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove-0e86fd99dfa6-x86_64-unknown-linux-gnu.tar.gz) | `groove`, `nerdss-data` and examples. No MPI required. |
| [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove-0e86fd99dfa6-x86_64-unknown-linux-gnu-ompi5.tar.gz) | Serial tools, MPI and hybrid runners. Tested with Open MPI 5.0.8. |
| [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove-0e86fd99dfa6-x86_64-unknown-linux-gnu-ompi4.tar.gz) | Same commands, built against Open MPI 4.1.8. |
| [Offline parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove-parallel-0e86fd99dfa6.tar.gz) | Locked dependencies and `REBUILD.md`. Follow [source installation](../rust/RSMPI_INSTALLATION.md) for MPICH or a custom MPI installation. |
| [Python wheel](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove_nerdss-0.5.0-cp310-abi3-linux_x86_64.whl) | Optional `import groove` interface for Linux x86-64. [Installation and profiles](python-installation.md). |
| [Python source and installer](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/groove-python-0e86fd99dfa6.tar.gz) | Vendored Rust dependencies, installation tool and lists of external Python wheels for offline preparation. |

Each binary package includes the optional [study driver](studies.md), the
local documentation index at `src/docs/README.md` and three PBS templates.
The driver uses Python 3.9+ on Linux. The native programs need no Python.

The standalone [Rayon executable](../rust/rayon/README.md) requires a source
build. Both MPI archives already include the threaded `groove-hybrid` runner.
The [release notes](../rust/releases/v0.5.0.md) explain why the binary build
revision in `BUILD.txt` precedes the release tag.

### Verify and extract one binary package

Start in a directory containing your downloaded archive and the release
[SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.5.0/SHA256SUMS).
The example selects the serial filename from the manifest. For an MPI
package set `variant=-ompi5` or `variant=-ompi4` in the first line.
Only the selected archive needs to be present. The commands create a new installation
under `$HOME/Apps/GROOVE` and leave existing versions untouched.

```bash
variant=
archive=$(awk -v suffix="$variant" '$2 ~ ("-x86_64-unknown-linux-gnu" suffix "[.]tar[.]gz$") {print $2}' SHA256SUMS)
prefix="$HOME/Apps/GROOVE/v0.5.0$variant"
(
  set -euo pipefail
  test -f "$archive"
  awk -v file="$archive" '$2 == file' SHA256SUMS | sha256sum --check --strict
  mkdir -p "$HOME/Apps/GROOVE"
  mkdir "$prefix"
  tar -xzf "$archive" --strip-components=1 -C "$prefix"
  cd "$prefix"
  sha256sum --quiet --check --strict SHA256SUMS
  bin/groove --version
)
bin="$prefix/bin"
model="$prefix/example"
```

Stop if either check fails. If the destination exists, use a verified copy or choose
a different empty location. The solver accepts absolute paths, so no shell
startup changes are necessary. For MPI, load the matching runtime and run
`bash "$prefix/check-mpi.sh"` inside the allocation.

### Build from a checkout

Skip this step if you used a binary package. The serial workspace needs
only Rust and Cargo. Release testing used Rust 1.100.0. From the repository root run

```bash
cargo build --release --locked --offline --bins --target-dir target
bin="$PWD/target/release"
model="$PWD/rust/tests/fixtures/pair"
```

## Run the two-molecule example

Use the `bin` and `model` paths from either route above. The `.inp` file
loads `A.mol` and `R.mol` from its directory. The coordinate file places the
molecules in contact. `--check` validates the input without starting a run.

```bash
work=$(mktemp -d "${TMPDIR:-/tmp}/groove.XXXXXXXX")
"$bin/groove" -f "$model/short.inp" --check
"$bin/groove" -f "$model/short.inp" -c "$model/contact.txt" \
  -s 123 --until 10 --out "$work/full"
"$bin/nerdss-data" counts "$work/full/copy_numbers_time.dat"
echo "Example output in $work/full"
```

The reader prints a header and 11 observations. The first two lines are

```text
Time (s),A(a),R(r),A(a!1).R(r!1)
0,1,1,0
```

At time zero each molecule has a free site and the bound-pair count is zero.
The final time is `1e-06` seconds. An experimental point-pair notice describes
a limitation when comparing larger systems with C++.

| File in `$work/full` | What it tells you |
|---|---|
| `copy_numbers_time.dat` | Counts for each observable over time |
| `trajectory.xyz` | Positions at the configured trajectory times |
| `restart.rsdat` | GROOVE state for a deterministic continuation |

## Resume and compare

Keep the model and run options fixed. For the second segment, the checkpoint
provides the positions and random state. `--until 10` is an absolute step,
so the continuation advances seven steps. Give each segment a new output path.

```bash
"$bin/groove" -f "$model/short.inp" -c "$model/contact.txt" \
  -s 123 --until 3 --out "$work/first"
"$bin/groove" -f "$model/short.inp" -r "$work/first/restart.rsdat" \
  --until 10 --out "$work/second"
"$bin/nerdss-data" join counts "$work/first/copy_numbers_time.dat" \
  "$work/second/copy_numbers_time.dat" > "$work/counts.csv"
cmp "$work/full/restart.rsdat" "$work/second/restart.rsdat"
cmp "$work/full/copy_numbers_time.dat" "$work/counts.csv"
```

Both comparisons are silent on success. `join counts` checks the shared
endpoint and keeps one copy. This model writes every step. Other schedules
can add a measurement at the split, so read the [joining rules](../rust/DOWNSTREAM.md#joining-consecutive-restart-segments)
before comparing a different model. Distributed checkpoints have a
[manifest and rank shards](../rust/mpi/README.md#distributed-checkpoints-output-and-load-balancing).

## Move to your own input

1. Create a persistent study directory with the `.inp` file, molecule
   templates, initial coordinates and any changes applied at restart. The
   temporary example above can disappear when the allocation ends.
2. Run `groove -f model.inp --check` with the actual template and profile
   options. Use `--describe` to inspect the resolved model. Keep
   `--nerdss-1.4` on every segment when using the [1.4 profile](../rust/UPSTREAM_COMPATIBILITY.md).
3. Start with a short `--until` limit. Record the executable version, seed,
   model files, command and execution mode with the output. Save the original
   checkpoint before changing the schedule or applying new rates.

| Symptom | First check |
|---|---|
| A molecule template is missing | Keep files beside the input or [supply the template directory](../rust/README.md#selecting-a-complete-template-directory). |
| The output path already exists | Create the parent only. GROOVE creates the `--out` directory itself. |
| A restart rejects the model | Recover the same profile, original model and ordered input edits. For a [C++ archive](../rust/SERIAL_EXCHANGE.md), keep its matching random state. |
| The launcher or MPI library does not match | Check the selected [runtime and executable](../rust/MPI_COMPATIBILITY.md#selection-and-installation) on every node. |
| The input checks but a run fails | Check [model and solver limits](../rust/COMPATIBILITY.md#choosing-a-workflow). Validation does not exercise initial placement or subsequent reactions. |
