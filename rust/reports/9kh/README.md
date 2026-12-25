# Rigid template additions after births and losses

At `9fa9383ea5b7ee86e05fde0d07aff1b3d89e5cba` a soluble rigid
system can add templates after population changes. Follow the
[ordered files](../../tests/rigid_rates.rs) in full on every restart.
New copies use consecutive IDs beginning at the previous next ID.
A removal never makes an ID available again. Rate edits preserve the
insertion boundaries and the existing per-type monomer order.

[341923](341923.log.txt) checks two cases in both geometries. In one,
the two original A copies disappear. Adding two B and three C copies
then uses IDs 2 through 6. In the other, sources produce children
before two successive batches. Free members of the old D type retire,
then the F and G populations disappear together. The next F birth
follows the last issued G ID. The native and RX1 continuations agree
on IDs, states, links, counts, observations, XYZ and generator state.
Restores reject a different prefix, missing boundaries and inconsistent
ranges even with updated file digests.

The native v48 header wraps the previous population layout and stores
each batch start in chronological order. Tagged serial files append
`RA1` and the same starts inside RX1. The number of starts follows
from the model prefix. A C++ writer can discard this information.
Keep the original tagged files when continuing a Rust trajectory.
Old layouts remain unchanged until a changing parent adds a template.
[9ki](../9ki/protocol.md) covers the distributed NRAM5 equivalent.

[341783](341783.log.txt) records [#310](https://github.com/LifeWorks/GROOVE/issues/310)
on the first build. [341833](341833.log.txt) records
[#311](https://github.com/LifeWorks/GROOVE/issues/311) during strict
Clippy. [341886](341886.log.txt) and 341923 passed all 18 focused tests.
The final [summary](summary.tsv) retains 803 serial, 693 functional and
12 rigid region tests in overlapping groups.

```sh
python3 -B rust/reports/9kh/check.py | diff -u rust/reports/9kh/summary.tsv -
```
