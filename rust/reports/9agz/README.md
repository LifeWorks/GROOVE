# GROOVE command and default selection checks

After [the first candidate](../9agy/README.md) the maintainer selected rsmpi and Open MPI 5 as MPI defaults and requested the `groove` name. This changes package metadata, command entry points, help, setup and distribution. Keep the solver, historical [performance matrix](../9agv/README.md), [scientific checks](../9agw/README.md), and previously published releases intact.

[377336](377336.log.txt) ran [34b0de7b](https://github.com/LifeWorks/GROOVE/commit/34b0de7be174b8c6216866e218697dc414ebb8bf) on gpu015 with four CPU slots. With no MPI environment or wrapper on PATH the selector found `/usr/local/openmpi/5.0.8/bin/mpicc` and the `sm` component. The [new and previous commands](377336.commands.tsv) gave identical directories to the default `cargo run` for the rigid fixture through step 10 with seed 17. Each [usage block](377336.usage.tsv) identified the canonical command. The [driver](../../pbs/groove_commands.pbs) checked plain and hybrid rsmpi, plain and hybrid direct Open MPI, serial and Rayon. It also checked the renamed optional CUDA probe with Cargo without executing it. All six [lockfiles](377336.locks.sha256) remained intact.

The first [CI attempt](https://github.com/LifeWorks/GROOVE/actions/runs/52258317039) stopped at rustfmt. Shortening the test executable name allowed an argument list in `rust/tests/bonded.rs` to fit on one line. Formatting that assertion made no change to the test.

[Job settings](queue.tsv) · [six queues](scheduling/decisions.tsv) · [hosts](scheduling/hosts.tsv) · [commands](scheduling/submissions.tsv) · [accounting](receipts.tsv).
