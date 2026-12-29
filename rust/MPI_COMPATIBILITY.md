# MPI compatibility for GROOVE

## 0.5.0 study support

[Version 0.5.0](releases/v0.5.0.md) keeps the 0.4.0 MPI selection and checkpoint
formats. The optional [study driver](../docs/studies.md) wraps deterministic
runs on one host. For multiple hosts, distributed output or sharded
continuation, launch the solver directly as shown below.

## 0.4.0 release

Use `groove-mpi` or `groove-hybrid` with rsmpi. The default in a fresh Kodiak environment is Open MPI 5.0.8. The solver options and checkpoint formats have not changed. The [current adapter matrix](MPI_BACKEND_FEATURE_MATRIX.md) and [cross-adapter continuations](reports/9agw/README.md) cover different MPI implementations, rank counts and solver modes. See [fresh installs](RSMPI_INSTALLATION.md) and the [backend decision](MPI_BACKEND_DECISION.md). The [tuning guide](MPI_TUNING_GUIDE.md) includes a two-host UCX example and measured CPU layouts. The direct Open MPI programs are fallbacks. Portable and direct MPI binaries each require their own matching runtime.

Kodiak supplies three different UCX installations in this study. The [measured paths](reports/9agv/377230.transports.tsv) for Open MPI 4 and 5 use 1.20.0 and 1.21.0 respectively. Both selected `rc_mlx5/mlx5_0:1`. Forcing the separate 1.18.0 module with the 5.0.8 build produced the [incompatibility recorded in 377190](reports/9agr/README.md). Prefer the qualified library of the selected MPI installation. Use OB1 and TCP if a matching UCX installation or working fast port is unavailable. A shared library or an active port alone does not establish the route.

## Command names

If you have a binary archive, [verify the installation](../docs/getting-started.md#verify-and-extract-one-binary-package)
and run the [single-host PBS example](../docs/kodiak.md). Both Open MPI
archives contain the serial tools and all four MPI executables. Build the
standalone `groove-rayon` [from source](rayon/README.md). The compatibility
names below preserve the adapter selected by older scripts.

| Use | Current command | Compatibility command | Cargo source |
|---|---|---|---|
| Serial | `groove` | `nerdss-rs` | `rust` |
| Local workers | `groove-rayon` | `nerdss-rs-rayon` | `rust/rayon` with `rayon` |
| MPI default | `groove-mpi` | `nerdss-rs-rsmpi` | `rust/rsmpi` |
| Hybrid default | `groove-hybrid` | `nerdss-rs-rsmpi-hybrid` | `rust/rsmpi` with `hybrid` |
| Direct Open MPI | `groove-mpi-native` | `nerdss-rs-mpi` | `rust/mpi` |
| Direct hybrid | `groove-hybrid-native` | `nerdss-rs-hybrid` | `rust/hybrid` |
| Analysis | `nerdss-data` | Unchanged | `rust` |

Historical names keep their original adapter. To adopt rsmpi, change the executable path in a previous direct job to `groove-mpi` or `groove-hybrid`. Direct and portable programs can coexist. The package identifier for the core changed to `groove`, so change `cargo -p nerdss-rs` selections to `-p groove`. Existing `nerdss_rs` library imports and `NERDSS_*` environment settings still work.

[Version 0.3.1](releases/v0.3.1.md) shipped the historical commands and used a direct Open MPI 4 baseline. The [matched benchmarks](MPI_BENCHMARK_REPORT.md) document where 4 still has a startup advantage. The [maintainer decision](MPI_BACKEND_DECISION.md) for 0.4.0 favors a common interface across installations. Rebuild or select a matching package for each MPI implementation. Do not mix libraries across ranks. Serial and Rayon remain independent of MPI.

| Path | Open MPI 4.1.8 | Open MPI 5.0.8 | MPICH 4.1.1 |
|---|---|---|---|
| Direct `groove-mpi-native` and `groove-hybrid-native` | Verified | Verified | Use rsmpi |
| Default `groove-mpi` and `groove-hybrid` | Verified | Verified | Verified with OFI TCP |
| Native and distributed restart, switching from four ranks to two with two workers each | Verified | Verified | Verified through rsmpi |
| Native scheduler launch on n048 and n049 | Verified | Verified | Hydra uses assigned hosts |
| Native launch on n100 and n097 | Startup timeout | Startup timeout | Outside this diagnostic |
| Alternative PBS host launcher on n100 and n097 | Two-rank replay passed | Two-rank replay passed | Outside this diagnostic |

The [build and P11 comparison](reports/9agm/README.md) and [two-host exception](reports/9agp/README.md) describe exact scope. No other releases in the supported major series were qualified on hardware. For published **0.3.0** MPI archives continue to load Open MPI 4.

## Kodiak inventory

The [module and runtime log](reports/9agl/377088.log.txt) records the actual paths, wrappers, launcher versions, linked dependencies, component lists and four-rank reduction. [PBS 377088](reports/9agl/README.md) verified two physical hosts per MPI implementation with the allocated nodes only.

| Module | Prefix | Observed configuration |
|---|---|---|
| `openmpi4/gcc/4.1.8` | `/cm/shared/apps/openmpi4/gcc/4.1.8` | Built with GCC 14.2.0. ORTE, RAS and PLM tm, libmpi.so.40, external hwloc, OB1 with self, vader and TCP. |
| `openmpi/5.0.8` | `/usr/local/openmpi/5.0.8` | Built with GCC 11.5.0. PRRTE, RAS pbs, PLM tm, libmpi.so.40, bundled PMIx and hwloc, system UCX libraries, OB1 with self, sm and TCP. The module sets PATH and library paths without MPI_HOME. |
| `mpich/ge/gcc/64/4.1.1` | `/cm/shared/apps/mpich/ge/gcc/64/4.1.1` | GCC wrapper, CH4 OFI, libmpi.so.12 and Hydra. The installation recognizes PBS allocations. Use fork on one host and the allocated host list with Hydra across hosts, with the TCP provider from [#579](reports/9aci/build.md). Requires the separate rsmpi build. |
| `gcc/11.5.0` | system GCC | Active compiler for all three probe builds. The module adds no compiler directory. |
| `gcc/15.2.0` | `/usr/local/gcc/15.2.0` | The module selects the corresponding GCC and runtime library paths. |
| `ucx` | `/cm/local/apps/ucx/1.18.0` | The module exposes UCX 1.18.0, including TCP and verbs transports. Both Open MPI builds list the UCX PML. The comparison uses the same OB1 and TCP configuration on both, without loading an additional UCX. |

## Migration references

* Open MPI documents [C ABI compatibility](https://docs.open-mpi.org/en/v5.0.8/version-numbering.html) with the 4.x series. A common library name does not identify the selected runtime. Use a matched build and installation throughout each allocation.
* The [5.0 change log](https://docs.open-mpi.org/en/v5.0.8/release-notes/changelog/v5.0.x.html) and [transport guide](https://docs.open-mpi.org/en/v5.0.8/tuning-apps/networking/shared-memory.html) document the transition from `vader` to `sm`. The native launch settings use each version's canonical name.
* The [MCA migration guide](https://docs.open-mpi.org/en/v5.0.8/mca.html) and [launcher options](https://docs.open-mpi.org/en/v5.0.8/man-openmpi/man1/mpirun.1.html) distinguish Open MPI parameters from PRRTE and PMIx settings. Keep PML and BTL settings in the MPI layer. Use PRRTE settings for its runtime.
* Follow the [PBS guide](https://docs.open-mpi.org/en/v5.0.8/launching-apps/tm.html) to inspect the scheduler components. On Kodiak `ompi_info` reports the Open MPI 4 runtime components and `prte_info` reports the 5.0.8 components. The latter shows `ras: pbs` alongside `plm: tm`. Do not edit `PBS_NODEFILE`.

## Selection and installation

1. Use the serial package without MPI. For Linux x86-64 MPI binaries, choose the `-ompi4` or `-ompi5` archive that matches your runtime. Verify its external checksum, extract into a new directory, then run `sha256sum --check --strict --quiet SHA256SUMS` inside it. In the active module environment use `bash check-mpi.sh`. This preflight uses the installation's wrapper and launchers as well as the resolved library. The runner itself needs a matching runtime on **every** node.
2. For source builds use [the shared Bash selector](mpi/openmpi.sh) in the job or a subshell. `GROOVE_OPENMPI=auto` (the default) examines `MPICC` or `mpicc` on PATH. Without a wrapper it selects the Kodiak 5.0.8 tree. `GROOVE_OPENMPI=4` or `5` selects that Kodiak installation if present, otherwise the matching active installation. `GROOVE_MPI_PREFIX=/absolute/path` chooses an explicit installation. Start a clean job or subshell for each choice. Never stack incompatible modules. The helper changes only the calling process environment.
3. The selector expects the same bin directory and release for the C wrapper, `mpiexec` and `mpirun`, including the OpenRTE banner used by 4.1.8. The [direct Cargo build script](mpi/build.rs) also validates the C wrapper, requested major, MPI library and link directories for the direct and hybrid workspaces. Run `groove_mpi_link PATH_TO_RUNNER` in Bash after a build. A shared `libmpi.so.40` name alone cannot establish the version.
4. For Rayon and hybrid builds prepare locked dependencies or use the offline archive's `REBUILD.md`. For MPICH follow the [rsmpi instructions](RSMPI_INSTALLATION.md) in the 0.4.0 offline tree or full checkout. The 0.3.1 offline bundle lacks the rsmpi dependencies. The existing rsmpi adapter generates installation-specific bindings and needs libclang at build time.

5. The [Open MPI installer](mpi/install.sh) accepts a new prefix. Run `bash rust/mpi/install.sh /path/to/new/prefix` from the checkout or the offline source. Its default `GROOVE_MPI_BACKEND=rsmpi` builds both portable commands. Set `GROOVE_MPI_BACKEND=native` for the direct pair or `both` for all four. Copy the whole `bin/` directory to relocate the programs and their relative links. This setting controls installation only. The executable name selects the adapter at runtime. The MPICH procedure is [separate](RSMPI_INSTALLATION.md).

## Bash on an allocated single host

Run in a fresh four-CPU PBS allocation from the checkout. The example builds the default rsmpi executable from a prepared Cargo cache or vendored source and continues with fewer ranks. A clean Bash environment with `module load openmpi/5.0.8` and `GROOVE_OPENMPI=auto` also selects 5.0.8. Explicitly load `openmpi4/gcc/4.1.8` for the older runtime.

```bash
(
  set -euo pipefail
  export PATH="$HOME/.cargo/bin:$PATH"
  source rust/mpi/openmpi.sh
  run="$PWD/target/pbs/${PBS_JOBID:?}"
  mkdir -p "$run"
  export CARGO_TARGET_DIR="$run/ompi-$GROOVE_OMPI_VERSION"
  cargo build -j4 --locked --offline --release --manifest-path rust/rsmpi/Cargo.toml --bin groove-mpi
  exe="$CARGO_TARGET_DIR/release/groove-mpi"
  echo "rsmpi $GROOVE_OMPI_VERSION groove-mpi" >"$run/selection.txt"
  groove_mpi_link "$exe"
  model=rust/tests/fixtures/rigid/box.inp
  launch=(mpiexec --host "$(hostname):4" --bind-to none --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM")
  "${launch[@]}" -n 4 "$exe" -f "$model" -s 123 --until 3 --out "$run/start"
  "${launch[@]}" -n 2 "$exe" -f "$model" -r "$run/start/restart.rsdat" --until 10 --out "$run/rest"
)
```

## Fish

From the checkout on the login node select an eligible queue using the [current availability procedure](TESTING.md#queue-selection). The example uses capybara when available. The Bash job handles MPI selection, so Fish does not need to source a Bash initialization file.

```fish
begin
    set -l queue capybara
    set -l revision (git rev-parse HEAD)
    mkdir -p target/pbs-logs
    qsub -o target/pbs-logs/ -q $queue -v "REVISION=$revision" rust/pbs/mpi_examples.pbs
end
```

For a package already extracted inside an allocation, the following checks the 5.x installation and runs its example. Set the prefix to the 4.x tree for an `-ompi4` archive.

```fish
begin
    set -l prefix /usr/local/openmpi/5.0.8
    set -lx PATH $prefix/bin $PATH
    set -lx LD_LIBRARY_PATH $prefix/lib $LD_LIBRARY_PATH
    set -lx GROOVE_MPI_PREFIX $prefix
    set -q PBS_JOBID; or exit 2
    set -l run "$PWD/target/pbs/$PBS_JOBID"
    mkdir -p "$run"
    bash check-mpi.sh
    and mpiexec -n 2 bin/groove-mpi -f example/short.inp -c example/contact.txt -s 123 --local-contacts --out "$run/fish"
end
```

## PBS with two hosts

For a literal two-host Bash job save the following script outside the checkout. Submit it from the checkout after creating `target/pbs-logs` with `qsub -o target/pbs-logs/ -q "$Q" /path/to/job.pbs`. Add `-v GROOVE_OPENMPI=4` before the path for the other supported installation. The sample uses the cluster's shared working directory. Use a new output directory per job. The [comparison driver](pbs/mpi_matrix.pbs) includes an example of selecting the interface routed to the PBS peer.

```bash
#!/bin/bash
#PBS -N groove-example
#PBS -l select=2:ncpus=2:mpiprocs=2:mem=6gb
#PBS -l place=scatter
#PBS -l walltime=00:12:00
#PBS -j oe
#PBS -o target/pbs-logs/
#PBS -R oe
set -euo pipefail
cd "${PBS_O_WORKDIR:?}"
run="$PWD/target/pbs/${PBS_JOBID:?}"
mkdir -p "$run"
exec >"$run/job.log" 2>&1
trap 'echo "exit=$?"' EXIT
export PATH="$HOME/.cargo/bin:$PATH"
peer=$(awk -v me="$(hostname -s)" '{split($1,h,"."); if(h[1]!=me){print $1; exit}}' "$PBS_NODEFILE")
address=$(getent ahostsv4 "$peer" | awk 'NR==1{print $1}')
iface=$(ip -o route get "$address" | awk '{for(i=1;i<NF;i++) if($i=="dev"){print $(i+1);exit}}')
export OMPI_MCA_btl_tcp_if_include="${iface:?}"
source rust/mpi/openmpi.sh
export CARGO_TARGET_DIR="$run/build" RAYON_NUM_THREADS=2
cargo build -j2 --locked --offline --release --manifest-path rust/rsmpi/Cargo.toml --features hybrid --bin groove-hybrid
exe="$CARGO_TARGET_DIR/release/groove-hybrid"
echo "rsmpi $GROOVE_OMPI_VERSION groove-hybrid"
groove_mpi_link "$exe"
timeout -k 15s 150s mpiexec -n 2 --map-by ppr:1:node:PE=2 --bind-to core \
  --mca pml ob1 --mca btl "self,$GROOVE_OMPI_SHM,tcp" -x RAYON_NUM_THREADS \
  "$exe" -f rust/tests/fixtures/rigid/box.inp -s 123 --until 10 --out "$run/hybrid"
```

Use the default PBS-native launcher first. For the documented n100/n097 limitation, prefer the verified n048/n049 pair when available. [#641](https://github.com/LifeWorks/GROOVE/issues/641) stays open. If site policy permits it, the [bounded diagnostic](pbs/mpi_bootstrap.pbs) uses only the two PBS-assigned hosts with the alternative process launcher. It sets each worker variable explicitly inside the wrapper ([#642](https://github.com/LifeWorks/GROOVE/issues/642)). Do not assume a remote process inherits the lead node's environment. For a known common interface, set `GROOVE_MPI_IFACE` before sourcing the helper to select the OB1 TCP and corresponding ORTE or PRRTE interface. This alone did not resolve the native startup issue on that pair.

## Profiling

`NERDSS_MPI_PROFILE=1` retains the existing per-rank collective records. Optional `NERDSS_MPI_STARTUP=1` adds one `mpi_startup` and one `mpi_solve` record on each rank's stderr. The defaults leave solver files and CLI behavior unchanged. See the [benchmark methodology](MPI_BENCHMARK_REPORT.md) for timing definitions.
