# Open MPI build and distributed statistics

[Build 9916c351](https://github.com/LifeWorks/GROOVE/commit/9916c3515182ccf35b734e7fdd049a3ef34dfb15) uses the 0.3.0 simulator code, the 0.3.1 workspaces, version detection and optional startup timing. [73734ca0](https://github.com/LifeWorks/GROOVE/commit/73734ca08229b9fffa978bc45d81156e5a9294c0) moves the existing launch scripts to the same environment selector. The [queue records](queue.tsv), [host choices](scheduling/hosts.tsv), [decisions](scheduling/decisions.tsv), [receipts](receipts.tsv) and [raw hashes](logs.sha256) cover all five jobs. Subsequent jobs also consider rose.

| PBS job | Host and MPI | Checks |
|---|---|---|
| [377095](377095.log.txt) | n100, Open MPI 5.0.8 | [8 binaries](377095.binaries.sha256), [40 collective records](377095.collectives.tsv) |
| [377097](377097.log.txt) | n049, Open MPI 4.1.8 | [8 binaries](377097.binaries.sha256), [40 collective records](377097.collectives.tsv) |
| [377098](377098.log.txt) | n098, MPICH 4.1.1 | [5 binaries](377098.binaries.sha256), [40 collective records](377098.collectives.tsv) |
| [377099](377099.log.txt) | n050, Open MPI 4.1.8 | [17 intervals](377099.intervals.tsv) |
| [377100](377100.log.txt) | n100, Open MPI 5.0.8 | [17 intervals](377100.intervals.tsv) |

The [build driver](../../pbs/rsmpi_build.pbs) vendors dependencies offline, then uses an empty Cargo home. The rsmpi contract passed on one and four ranks with each MPI. Each portable runner and its hybrid variant reproduced the serial rigid-body directory. All four Open MPI executables resolved the library from the requested wrapper. Both installations passed the compiler banner tests and the launcher selection and mismatch tests.

The [rotation driver](../../pbs/domain_rotation.pbs) ran the same [8,192-seed P11 protocol](../9fb/protocol.md) using one rank, two ranks with two workers each and four ranks. All six tables match the [historical record](../9fb/metrics.tsv) byte for byte. Both interval tables also match the [original intervals](../9fb/intervals.tsv), including the original margins. No simulation parameter or statistical decision rule changed.
