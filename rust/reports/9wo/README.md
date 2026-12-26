# Free return on a distributed restart

[366123](366123.log.txt) at `47eddba7` passed the remaining distributed
condition of [#455](https://github.com/LifeWorks/GROOVE/issues/455).
The [test](../../tests/common/point_origins.rs) reuses the state conversion
and free return from [the serial test](../9wh/README.md). It starts at
step 2 from both a native and a C++ file. A disabled return and then
a rate edit are applied to existing types.

The in-process transport compared the files from one owner followed
by a four-way repartition against four direct owners. At step 5 it
compared two direct owners against the same two owners resuming the
four-owner cut. Both paths were byte-equal for each source. This is
specific to the edit, independent of the final Open MPI acceptance.

See the [parameters](queue.tsv), [placement](scheduling/decisions.tsv)
and [exit status](receipts.tsv).
