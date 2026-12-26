# Elapsed seconds on spatial owners

[365997](365997.log.txt) at `53424838` passed the exact
[handoff control](../../tests/common/assembly_origins.rs) and all
73 space tests with overlapping coverage. [Options](queue.tsv) and
[receipt](receipts.tsv) record the target and placement.

The in-process test transport uses four owners on import and two after
repartitioning at step five. Every point owner's first and last time
must be 20 and 29 microseconds, or 24 and 29 on the split. With rigid
motion at 0.3 microseconds per update the corresponding times are 20,
21.2 and 22.7. No new reaction model was needed. The TIME1 record is
present only when the manifest needs the additional clock. Normal
steps do not send a clock. This is a transport test, distinct from
the final Open MPI regression.
