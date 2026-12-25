# Entry probes on original P11 workloads

[358813](reactive/spans.tsv) and [358897](rigid/spans.tsv) used n048
and n049 on capybara. [358811](358811.log.txt) stopped before sampling
on n099 and n100 with the [#263](https://github.com/LifeWorks/GROOVE/issues/263)
hardware timeout. Keep the [allocation](interrupted/allocation.txt)
and all [receipts](receipts.tsv). The retry used the same solver,
driver, resources and duration.

All 216 launches, 504 rank records and 10,080 steps passed the
[protocol](protocol.md). See the [rigid](rigid/startup.tsv) and
[reactive](reactive/startup.tsv) records for every rank. File, event,
checkpoint and exchange decisions matched between modes. Only the
two additional allgathers per synchronized rank changed MPI totals.

For four ranks and one worker per rank in the strong series, times
below are independent medians of three rank maxima, in milliseconds.

| Model | Mode | Output setup | Ready wait | First step wait | 20 steps | From entry |
|---|---|---:|---:|---:|---:|---:|
| Rigid | Base | — | — | 9.519 | 128.983 | — |
| Rigid | Observe | 30.042 | 0 | 11.318 | 132.558 | 155.703 |
| Rigid | Sync | 27.453 | 4.639 | 3.804 | 126.685 | 155.299 |
| Reactive | Base | — | — | 17.518 | 707.000 | — |
| Reactive | Observe | 25.491 | 0 | 19.196 | 714.046 | 732.056 |
| Reactive | Sync | 30.231 | 6.016 | 14.364 | 709.778 | 740.756 |

Synchronization shifts some waiting before step one. Including setup
does not show a consistent gain. The large delay in [9tn](../9tn/README.md)
did not recur here. Keep both probes off by default. No historical
outlier or complete P11 measurement has been removed. The entry
duration omits earlier initialization and work outside the timers.
