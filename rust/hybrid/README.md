# Open MPI with Rayon per rank

Use the [0.4.0 tuning guide](../MPI_TUNING_GUIDE.md) and [equal-core comparison](../PARALLEL_SCALING_REPORT.md) before increasing threads. The [two-host PBS example](../reports/9agx/README.md) uses two ranks per host and two workers per rank. `RAYON_NUM_THREADS` counts workers per rank. Reserve separate physical cores for every pool. The optional [rsmpi hybrid build](../RSMPI_INSTALLATION.md) has the same worker and restart contract.

The hybrid executable uses the same solver, argument parser, Open MPI 4 or 5
transport and native checkpoint formats as the other runners. It requests
`MPI_THREAD_FUNNELED` before creating the rank's private pool. Only the
initializing thread communicates. A weaker runtime thread level aborts the
job. The original MPI-only executable continues to call `MPI_Init`.

Prepare the optional cache with
`cargo fetch --locked --manifest-path rust/hybrid/Cargo.toml`.
[Select a queue](../TESTING.md#queue-selection) and create `target/pbs-logs`. For Open MPI 5 submit
`qsub -o target/pbs-logs/ -q "$Q" -v GROOVE_OPENMPI=5 rust/pbs/hybrid.pbs`
from the repository root. Use `GROOVE_OPENMPI=4` for the Kodiak default. This job builds
the executables and tests one rank with four workers, two ranks with two
workers each, and four ranks with one worker each.

For a custom run in a PBS allocation with four CPUs on one node and the
[selected Open MPI environment](../MPI_COMPATIBILITY.md), the following example uses two
ranks with two workers per rank. Build from the repository root.

```bash
source rust/mpi/openmpi.sh
cargo build --manifest-path rust/hybrid/Cargo.toml --locked --offline --release -j1
export RAYON_NUM_THREADS=2
mpiexec -np 2 --map-by slot:PE=2 --bind-to core --report-bindings \
    rust/hybrid/target/release/nerdss-rs-hybrid \
    -f sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp \
    --resident-motion -s 123 --until 10 --out hybrid
```

Allocate at least ranks per node times workers per rank CPU slots on
each node. The default is one worker per rank. Review the binding log
before drawing performance conclusions. Repeat model flags on resume.

* The default distributed path uses owner-local independent motion and
  partitions site queries. Global reaction decisions remain ordered.
* `--resident-motion` keeps independent coordinates on their current
  owners. `--local-motion` distributes motion packets from rank zero.
  Ungrouped independent packets can be transformed in parallel. Fixed
  groups and implicit surface transforms retain their existing order.
* `--local-contacts` uses routed halo data and the deterministic grid on
  each rank. Rank zero still owns the reaction graph and performs
  selection. See [MPI modes and limits](../mpi/README.md).

The checkpoint contains neither rank count nor worker count. A native
snapshot can be read in serial, Rayon, MPI or hybrid mode for supported
models. Original MPI CIF files do not carry enough state to reconstruct
the RNG.
