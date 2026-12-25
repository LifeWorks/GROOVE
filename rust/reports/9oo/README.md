# Mixed plane origins under MPI repartition

[348376](348376.log.txt) and [348378](348378.log.txt) tested
`f82fa876` with driver `038783b1`. For each [edit](protocol.md) all
24 starts passed their nine scheduled segments and 912 frames.
There were 72 matching path pairs per edit. The comparisons include
fresh one versus four ranks, held one versus four and one versus
four with both edits and hierarchical redistribution. The step-five
tail on three ranks agrees with the corresponding full suffix.

[check.py](check.py) verifies all IDs through their ordered states,
starting populations, observations, schedules and equivalent output
digests. Each edit gave six U to P events, twelve P to Q and six
unchanged Q controls. The 417 migrations per edit sum all recorded
segments, including repeated time ranges. They include other bodies.
See [summary](summary.tsv), [stop](stop.tsv), [slow](slow.tsv) and
[state histories](stop_events.tsv) for [both edits](slow_events.tsv).
