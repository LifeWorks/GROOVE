# Multiple template additions after distributed turnover

[342043](342043.log.txt) generated 128 [segments](segments.tsv)
and 256 [checkpoint records](components.tsv) at solver
`9fa9383ea5b7ee86e05fde0d07aff1b3d89e5cba` and driver `9479015d`.
The [eight cases](summary.tsv) exercise both geometries. The first
batch adds two D members at step 4. The second adds one E and three F
at step 7. Both the rank headers and the manifest preserve the initial
ID of each batch, even when all members of a type disappear.

In the three-source cases the first addition starts at 24 with seven
earlier IDs already retired. After the second addition, 25 of the 53
issued IDs remain. The branch with sources disabled finishes with
one body. Restoring the rates with the same starting population yields
33. Reversing the two initial sources changes the first ID of D from
23 to 24. Corresponding MPI layouts and worker counts agree in each
case. The [driver](../../pbs/domain_rigid_batches.py) independently
reconstructs which type was issued at each ID and checks the counters.

[342158](review/342158.log.txt) reloaded [56 cuts](cuts.zip) from
`155c06ac` without the producer directory. It verified all
[168 continuations](review/summary.tsv), 456 component digests and
1,176 output digests. See the [protocol](protocol.md) and
[reproduction steps](../../TESTING.md#rigid-additions-after-turnover).

```sh
python3 -B rust/reports/9ki/check.py | diff -u rust/reports/9ki/summary.tsv -
```
