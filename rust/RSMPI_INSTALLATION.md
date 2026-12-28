# Installing and running GROOVE MPI with rsmpi

The portable adapter supports the tested Open MPI 4.1.8, Open MPI 5.0.8 and MPICH 4.1.1 installations. The MPI default is rsmpi with Open MPI 5.0.8 on a clean Kodiak job. The direct adapter is still available. See the [command map](MPI_COMPATIBILITY.md#command-names). Serial users need only a Rust toolchain. From the repository or extracted parallel source root, `cargo build --locked --offline --release --bins` builds the serial simulator and data reader without MPI.

## Build environment

Use the [offline parallel source](releases/v0.4.0.md) in a fresh directory, or prepare a source copy with [cargo vendor](rsmpi/README.md). Start Cargo at the extracted root, with the hidden `.cargo/config.toml` and `vendor` still present. Verify `sha256sum --check --strict --quiet SHA256SUMS` there before building. The lockfiles fix version selection. Do not run `cargo update`.

Use the tested Rust 1.100.0, Cargo, a working C compiler, MPI headers and libraries, the selected `mpicc`, pkg-config and libclang. The Cargo dependency provides bindgen. There is no separate bindgen CLI step. Point `LIBCLANG_PATH` to the library directory if needed. After installation the binaries need the matching MPI launcher, runtime and selected network providers. Cargo, Rust and libclang are build tools. Treat each MPI installation as a separate target even across Open MPI majors. Never move a binary built with one implementation into a different MPI runtime.

In a Bash subshell in a Kodiak allocation, start from a clean module environment and use one installation. The following selects the default in a fresh shell. To use 4.1.8 instead, export `GROOVE_OPENMPI=4` before sourcing the helper. The [selector](mpi/openmpi.sh) only changes the current shell environment.

```bash
source rust/mpi/openmpi.sh
export BACKEND=ompi${GROOVE_OMPI_VERSION%%.*}
export LIBCLANG_PATH=/usr/lib64
```

For MPICH in a separate shell, use the corresponding Kodiak environment. The TCP provider is the qualified local choice. See [#579](https://github.com/LifeWorks/GROOVE/issues/579).

```bash
export BACKEND=mpich FI_PROVIDER=tcp
mpi=/cm/shared/apps/mpich/ge/gcc/64/4.1.1
export PATH="$mpi/bin:$PATH"
export LD_LIBRARY_PATH="$mpi/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export MPICC="$mpi/bin/mpicc" LIBCLANG_PATH=/usr/lib64
```

## Private installation and restart

Run inside an allocation with at least four physical cores on one host. This creates a dedicated installation prefix and output tree for the job. Set `GROOVE_RS_PREFIX` to a permanent user-owned location instead for a persistent installation. The Open MPI installer builds the pure and hybrid programs. Use `GROOVE_MPI_BACKEND=both` to also install the direct fallback commands. A prepared cache or the vendor tree is needed. For a prepared installation, set the two directories and skip the installation block.

```bash
export GROOVE_STUDY="$PWD/target/pbs/${PBS_JOBID:?}/portable-$BACKEND"
export GROOVE_RS_PREFIX="$GROOVE_STUDY/install"
export CARGO_TARGET_DIR="$GROOVE_STUDY/build"
mkdir -p "$GROOVE_STUDY"
if [[ $BACKEND == mpich ]]; then
    cargo install --locked --offline -j4 --path rust/rsmpi --features hybrid --bins --root "$GROOVE_RS_PREFIX"
else
    CARGO_BUILD_JOBS=4 bash rust/mpi/install.sh "$GROOVE_RS_PREFIX"
fi
model=rust/tests/fixtures/rigid/box.inp
if [[ $BACKEND == mpich ]]; then
    launch=(mpiexec -launcher fork -n 2)
else
    launch=(mpiexec --host "$(hostname):4" --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM" -n 2)
fi
"${launch[@]}" "$GROOVE_RS_PREFIX/bin/groove-mpi" -f "$model" -s 17 --until 4 --out "$GROOVE_STUDY/start"
```

Run the following in Fish with those exported variables and the same selected MPI environment. Starting `fish --no-config` in the Bash session inherits them. The two-rank hybrid continuation uses two workers per rank. The [deployment check](pbs/rsmpi_deploy.pbs) executes this block on an extracted pair of binaries.

```fish
set -lx RAYON_NUM_THREADS 2
set -l model rust/tests/fixtures/rigid/box.inp
set -l launch mpiexec -n 2
if test "$BACKEND" = mpich
    set launch mpiexec -launcher fork -n 2
else
    set launch mpiexec --host (hostname):4 --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM" -n 2
end
$launch "$GROOVE_RS_PREFIX/bin/groove-hybrid" -f "$model" -r "$GROOVE_STUDY/start/restart.rsdat" --until 10 --out "$GROOVE_STUDY/continued"
```

These commands are a four-core functionality check. For production binding and cross-host execution see [MPI tuning](MPI_TUNING_GUIDE.md). Use distinct output directories at each restart. The [restart matrix](reports/9agw/README.md) demonstrates moving from four pure ranks to two hybrid ranks across adapters. Reuse the checkpoint, never an executable from another runtime.

## PBS packaging check

In a full checkout set `queue` after inspecting available PBS resources, `source_job` to the completed offline archive job including its server suffix and `revision` to that archive's full source commit. A driver at a later revision may be selected explicitly with `DRIVER`.

```bash
mkdir -p target/pbs-logs
qsub -q "$queue" -o target/pbs-logs/ \
  -v "REVISION=$revision,SOURCE_JOB=$source_job,BACKEND=ompi5" rust/pbs/rsmpi_deploy.pbs
```

Each job checks the source archive, builds in empty Cargo homes, installs under private prefixes, records the link targets and timings, transfers the two compiled portable executables to another directory and exercises both shells. The temporary transfer archive is an installation test. The [0.4.0 release](releases/v0.4.0.md) has three platform-specific archives plus the offline source and checksum file.
