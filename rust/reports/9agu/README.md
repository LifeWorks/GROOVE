# Binaries for the single combined comparison

The source is [8b817a1d](https://github.com/LifeWorks/GROOVE/commit/8b817a1d23339aba301298cb9468bb51ce942ab7) ([CI](https://github.com/LifeWorks/GROOVE/actions/runs/52237213916)). All programs come from separate clean Git exports with Cargo lockfiles, vendored dependencies, initially empty Cargo homes and release builds. The [script](../../pbs/rsmpi_build.pbs) checks the selected runtime and compiler, link paths, one and four ranks, variable and empty messages, four-rank pure and hybrid output against serial, and the per-rank profile. Each portable build produced 40 checked collective totals. The MPI implementations have independent targets.

| Stack | Job and toolchain | Executable hashes | Collective counters |
|---|---|---|---|
| Open MPI 4 | [377229](377229.log.txt) · [toolchain](377229.toolchain.txt) | [manifest](377229.binaries.sha256) | [records](377229.collectives.tsv) |
| Open MPI 5 | [377224](377224.log.txt) · [toolchain](377224.toolchain.txt) | [manifest](377224.binaries.sha256) | [records](377224.collectives.tsv) |
| MPICH | [377227](377227.log.txt) · [toolchain](377227.toolchain.txt) | [manifest](377227.binaries.sha256) | [records](377227.collectives.tsv) |

[377225](377225.pbs.txt) never entered the script on n097. PBS [placed a system hold](377225.held.txt) after 21 attempts with status −3, as in [#407](https://github.com/LifeWorks/GROOVE/issues/407). The held job was withdrawn. The same revision and settings ran successfully on n049 as 377229. [Job variables](queue.tsv) · [scheduling](scheduling/decisions.tsv) · [hosts](scheduling/hosts.tsv) · [accounting](receipts.tsv).
