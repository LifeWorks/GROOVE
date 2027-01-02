# Install GROOVE and verify a restart

**[Download GROOVE 1.2.0 for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0)** · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/SHA256SUMS)

Use files from the same release. Install in a fresh directory to keep your previous version available.

For a point-and-click workflow use the separate [Linux native desktop](studio-installation.md)
and [illustrated tutorial](studio-tutorial.md). For a terminal or PBS, use
the serial or parallel archive described below. Each includes the Rust
command-line tools. Add the optional [Python package](python-installation.md)
for Jupyter or Qt playback. The [interactive 3D view](studio-trajectory.md) is included in the native desktop.
The [CLI walkthrough](cli-reference.md) uses the bundled replay example.

[Documentation](README.md) · [Kodiak and PBS](kodiak.md) · [Model reference](../rust/README.md#input-and-computation)

This walkthrough uses two molecules, seed 123 and ten simulation steps.
You will run the model once without interruption and once with a checkpoint
at step 3. Both runs should finish with identical checkpoints and counts.

Use Bash on a development machine. On Kodiak, prepare and run the example
in a [PBS allocation](kodiak.md). If you already ran the [README example](../README.md#build-and-run),
keep that shell open and skip to [Resume and compare](#resume-and-compare).

## Choose a package

Choose the serial, Open MPI 4 or Open MPI 5 archive
and `SHA256SUMS` from the matching [1.2.0 distribution](../rust/releases/v1.2.0.md).
Save the archive and manifest in a fresh folder.
Once installed, try [a writable example](first-project.md).
For a first simulation on Linux x86-64, choose the serial archive.
The short revision identifies a build. Obtain the full filename from
the manifest. Never mix files from different builds.

| Linux x86-64 package | Contents and prerequisites |
|---|---|
| Serial, ending in `-linux-gnu.tar.gz` | Start here. Includes `groove`, `nerdss-data` and examples. No MPI or Python required. |
| Open MPI 5, ending in `-ompi5.tar.gz` | Serial tools, MPI and hybrid runners. Match Open MPI 5.0.8. |
| Open MPI 4, ending in `-ompi4.tar.gz` | Same commands, built against Open MPI 4.1.8. |
| `groove-parallel-*.tar.gz` | Locked dependencies and `REBUILD.md`. See [source installation](../rust/RSMPI_INSTALLATION.md) for MPICH or a custom MPI. |
| `groove_nerdss-1.2.0-*.whl` | Optional `import groove`. Choose the [wheel for your platform](platform-support.md). |
| `groove-python-*.tar.gz` | Vendored Rust dependencies, [offline installer](python-installation.md) and external Python dependency lists. |
| `groove-studio-1.2.0-*-linux-x86_64.tar.gz` | [Native desktop and local solver](studio.md#explore-with-rust) for X11 with OpenGL. |
| `groove-studio-source-1.2.0-*.tar.gz` | Matching native desktop source, dependencies and offline build steps. |

Each serial or MPI package includes the optional [study driver](studies.md), the
local documentation index at `src/docs/README.md` and four PBS templates, including the [parameter study job](examples/experiment.pbs).
The driver uses Python 3.9+ on Linux. The native programs need no Python.

The standalone [Rayon executable](../rust/rayon/README.md) requires a source
build. Both MPI archives already include the threaded `groove-hybrid` runner.
The [release notes](../rust/releases/v1.2.0.md) explain how to identify
the build revision in `BUILD.txt`.

### Verify and extract one binary package

Start in a directory containing your downloaded archive and the matching
`SHA256SUMS` file.
The example selects the serial filename from the manifest. For an MPI
package set `variant=-ompi5` or `variant=-ompi4` in the first line.
Only the selected archive needs to be present. The commands create a new installation
under `$HOME/Apps/GROOVE` and leave existing versions untouched.

```bash
variant=
archive=$(awk -v suffix="$variant" '$2 ~ ("-x86_64-unknown-linux-gnu" suffix "[.]tar[.]gz$") {print $2}' SHA256SUMS)
prefix="$HOME/Apps/GROOVE/v1.2.0$variant"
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
