# GROOVE command and deployment checks

Use this record for the revised 0.4.0 candidate. The [first candidate](../9agx/README.md) is retained for reproducibility. Its filenames and checksums belong to the earlier build. The [command check](../9agz/README.md) covers the new and previous entry points. Use the [command table](../../MPI_COMPATIBILITY.md#command-names) and [offline install guide](../../RSMPI_INSTALLATION.md) for the new distribution.

The revised package check uses one commit for serial, Open MPI 4 and Open MPI 5 binaries, plus an independently reproduced offline source archive. It checks direct and portable continuations in both directions, the original serial replays, the printed Bash, Fish and PBS examples and clean installs for three MPI runtimes. Preserve each PBS record and every failure. This is a deployment check with the existing simulation and timing evidence.
