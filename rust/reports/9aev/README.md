# Complete rsmpi profiling evidence for issue #637

PBS [376513](../9aet/376513.log.txt) completed both four-rank runs and matched serial output, but the console kept only **five of eight** complete all-gather records. MPI had joined the start of one rank's line to another and separated the rank from its counts. The original log is preserved byte for byte. The unassigned fragments are excluded from the timing evidence.

[Issue #637](https://github.com/LifeWorks/GROOVE/issues/637) concerns the rsmpi build test. [#48](https://github.com/LifeWorks/GROOVE/issues/48) and [#99](https://github.com/LifeWorks/GROOVE/issues/99) covered separate profiling scripts. [44de20b2](https://github.com/LifeWorks/GROOVE/commit/44de20b23b9d5e96f473b5e842466612dea64e83) changes the [driver](../../pbs/rsmpi_build.pbs) and supplies a [collector](../../tools/rsmpi_profiles.py) and [negative tests](../../tools/test_rsmpi_profiles.py). Each rank writes stderr before the launcher combines its output. The collector reads the rank files, checks the five families once for each rank and rejects a missing file, duplicate, wrong owner, malformed duration or wrong call count. Diagnostics can still be read in the console.

| Implementation | PBS job | Raw records | Validated totals | Serial comparison |
|---|---|---|---|---|
| Open MPI 4.1.8 | [376517](376517.log.txt) | [8 files](profiles/376517) | [40/40](376517.collectives.tsv) | [13 files](376517.serial.sha256) match both adapters |
| MPICH 4.1.1 | [376518](376518.log.txt) | [8 files](profiles/376518) | [40/40](376518.collectives.tsv) | [13 files](376518.serial.sha256) match both adapters |

For each implementation, the one- and four-rank contracts completed six rounds with profiling disabled and six with profiling enabled. The box fixture ran ten steps with seed 17. Each of the four ranks in the rsmpi and hybrid runs made 26 all-gather calls and zero calls to the other four families. These counts apply to this fixture. The [rank hashes](profiles.sha256) preserve the individual streams. All nine output trees across the original run and both replacements match, including `restart.rsdat`.

The [source comparison](376513-376518.inputs.tsv) records the SHA-256 of each job's sorted input manifest and its 2,404 shared entries. Only the driver and the two Python files differ. The serial binary is identical in [376513](../9aet/376513.binaries.sha256), [376517](376517.binaries.sha256) and [376518](376518.binaries.sha256). The separately built MPI binaries have different digests. We compare their output and rank records. The simulation code and parameters were unchanged.

## Recheck

From the repository root run `python3 -B rust/tools/test_rsmpi_profiles.py` and `python3 -B rust/reports/9aev/check.py`. The checker requires the original failure, both replacement runs, all contracts, all rank totals and every output manifest. For fresh PBS runs use both [recorded requests](queue.tsv) after selecting [available queues](../../TESTING.md#queue-selection).

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
