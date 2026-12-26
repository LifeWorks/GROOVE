# Checking legacy trajectory counts after a timestep change

[366022](366022.log.txt) on `a9ea54ce` passed the targeted
[legacy XYZ restart case](../../tests/data.rs) and all 44 data tests,
including the targeted case. See [options](queue.tsv) and the
[receipt](receipts.tsv).

At step four the test declares 20 microseconds, then one 0.1 microsecond
step. The default timeline rejects the shifted table. The explicit
time origin accepts it at the same formatting precision. An iteration
column cannot be used with a seconds override. This covers the downstream
part of [#458](https://github.com/LifeWorks/GROOVE/issues/458).
