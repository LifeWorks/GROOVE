# Candidate deployment checks

[Task revisions](queue.tsv) · [placement](scheduling/hosts.tsv) · [queue snapshots](scheduling/decisions.tsv) · [submissions](scheduling/submissions.tsv) · [PBS accounting](receipts.tsv). Raw builds, example outputs and logs are retained under `target/pbs/<job>.bcm11` in the performance checkout.

## Published examples in the candidate guides

[377266](377266.log.txt) exited 2 before launching any solver. The second Git export resolved files relative to the extracted directory. [#646](https://github.com/LifeWorks/GROOVE/issues/646) tracks the [single-export correction](https://github.com/LifeWorks/GROOVE/commit/6c5255e3fc01e50ba10fed888170525214078fca).

[377268](377268.log.txt) passed on n045 and n046. The driver syntax-checked [all eight snippets](377268.examples.sha256) in the [tuning guide](../../MPI_TUNING_GUIDE.md) and [portable installation notes](../../RSMPI_INSTALLATION.md). It extracted and ran the printed two-host script with Open MPI 4 + OB1 on eight ranks and Open MPI 5 + UCX on four ranks with two workers per rank. The [summed event rows](377268.events.tsv) agree at all 33 timestamps. This checks the documented invocations. The [separate provider probes](../9agv/377230.transports.tsv) verify network selection for the timing matrix.
