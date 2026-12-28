# Default GROOVE MPI transport

For [0.4.1](../releases/v0.4.1.md) use [offline installation and shell examples](../RSMPI_INSTALLATION.md). The source bundle includes the locked portable dependencies. The [adapter matrix](../MPI_BACKEND_FEATURE_MATRIX.md), [audit](../MPI_BACKEND_AUDIT.md), [performance comparison](../PARALLEL_SCALING_REPORT.md) and [decision](../MPI_BACKEND_DECISION.md) document the supported production paths and the remaining differences. Select MPI separately for each clean build. `groove-mpi` and `groove-hybrid` use rsmpi by default. Direct MPI remains available via the `-native` programs.

This workspace supports Open MPI 4 and 5 and MPICH. Compare the
[direct Open MPI backend](../mpi/README.md). It shares the Rust solver,
the `Exchange` contract, collective operations and files with that backend.
The [0.3.1 checks](../reports/9agn/README.md) cover Open MPI 4.1.8, Open MPI 5.0.8 and MPICH 4.1.1, including cross-version restarts. The [earlier evaluation](../reports/9aci/README.md) covers Open MPI 4 and MPICH. On Kodiak use Open MPI 5.0.8 unless another installation has been selected.

## Prepare dependencies

Install Rust, a C toolchain, the development headers for the selected MPI
implementation and libclang for bindgen. Select the matching `mpicc` and
`mpiexec` on PATH. Use the corresponding library directory when resolving
shared libraries. Build once per MPI installation in a separate target
directory. For the rotation example include the shared module in `rust/hybrid/examples/rotation`. An executable compiled for one implementation cannot be
assumed to work under a different launcher.

From the repository root, on a connected machine with Cargo, run

```bash
cargo fetch --locked --manifest-path rust/rsmpi/Cargo.toml
```

For a disconnected compute host, either use this prepared Cargo cache or
transfer a copy of the source tree containing `rust/src`, `rust/rsmpi`,
`rust/rayon`, `rust/mpi/openmpi.sh`, the root and Rust manifests, lock files
and license. For the examples below include `rust/hybrid/examples/rotation`,
`rust/tests/common/sparse_contract.rs` and the input model directory as well. In a
fresh staging copy run

```bash
mkdir -p .cargo
cargo vendor --locked --offline --manifest-path rust/rsmpi/Cargo.toml \
  --versioned-dirs vendor > .cargo/config.toml
```

Include `vendor` and `.cargo/config.toml` in the transfer. Preserve the
individual crate licenses. Run Cargo from that copy's root so it finds
the configuration. The separate serial workspace needs no MPI or registry.

## Build inside a compute allocation

The following example uses Open MPI from a full checkout. For MPICH use the [separate setup](../RSMPI_INSTALLATION.md). Set `LIBCLANG_PATH`
to the directory containing libclang if auto-detection fails.

```bash
source rust/mpi/openmpi.sh
export CARGO_TARGET_DIR="$PWD/target/rsmpi-openmpi-$GROOVE_OMPI_VERSION"
cargo build --release --locked --offline --manifest-path rust/rsmpi/Cargo.toml \
  --features hybrid --bins --examples
mpiexec -n 4 "$CARGO_TARGET_DIR/release/examples/contract"
input=sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D/parms3d.inp
mpiexec -n 4 "$CARGO_TARGET_DIR/release/groove-mpi" \
  -f "$input" -s 123 --until 32 --out target/rsmpi-first
export RAYON_NUM_THREADS=2
mpiexec -n 2 "$CARGO_TARGET_DIR/release/groove-hybrid" \
  -f "$input" -r target/rsmpi-first/restart.rsdat --until 64 --out target/rsmpi-next
```

For the MPI-only executable omit `--features hybrid`. Allocate at least
one core per thread. Hybrid execution requests MPI_THREAD_FUNNELED.
Only the initializing thread calls MPI. The standard [CLI and distributed
restart rules](../mpi/README.md) apply. Use a fresh output directory per
launch. Set `NERDSS_MPI_PROFILE=1` for per-rank collective totals. Add
`--profile-exchange` in distributed mode to separate posting and waiting.

On Kodiak, use PBS for builds and launches. Follow the [verified build
procedure](../reports/9aci/build.md) and [queue selection](../TESTING.md#queue-selection).
The cluster MPICH jobs set `FI_PROVIDER=tcp` in their own environments
because the default device could not be initialized. This setting is
specific to that test configuration. See the [0.3.1 build and job variables](../TESTING.md#mpi-compatibility-for-031) for `BACKEND=ompi4`, `ompi5` and `mpich`. The earlier `ompi` value remains available. Intel MPI is unverified.
