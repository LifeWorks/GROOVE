# First distributed catalyst additions

Solver `109232ac` and driver `7c6e5379` ran the
[registered matrix](protocol.md). Both [347370 and 347371](receipts.tsv)
recorded the two initial runs and the intermediate edit. On the
first three-owner insertion the solver omitted the requested
transition file. That file was present before the addition on one,
four and two owners. [#347](https://github.com/LifeWorks/GROOVE/issues/347)
tracks loss of the parent output period.

Retain the partial [slow](slow.tsv) and [stop](stop.tsv) results and
their [slow](slow_steps.tsv) and [stop](stop_steps.tsv) states. Each
table ends before the first completed batch. The next comparison uses
the same driver with the output period inherited by the child model.
