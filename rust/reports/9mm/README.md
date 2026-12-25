# Restoring the original reaction order

Solver `b776a126` compares a complete normal reaction table first.
For plane-first conversions it can also parse the original arrangement.
That writer puts the catalyst before the plane in the two species lists
and detailed reactants, retaining declaration order in detailed products.
A mixed record or a change to a product index still fails. The same
comparison chooses the parent model when applying a rate edit.
[347481, 347483 and 347485](ci/receipts.tsv) passed 22 directed,
857 serial and 745 functional checks, including the #358 reproducer.

Driver `91879f2f` archived the inputs and complete step-one files in
[347499, 347501, 347503 and 347505](reference/receipts.tsv).
[347523, 347524, 347526 and 347528](replay/receipts.tsv) used the same
solver with the archives committed at `326c731a`. All eight tables
matched the first run byte for byte. These repeats use the same 288
histories. The [summary](summary.tsv) counts each history once.

* [48 original imports](../9ml/summary.tsv) previously affected by
  [#358](https://github.com/LifeWorks/GROOVE/issues/358) now agree
  through step ten, including observed labels, trajectories and RNG.
* All 1,152 native and 1,152 serial cuts and 576 returns agree.
* The remaining 240 starts are explicitly unavailable per
  [#357](https://github.com/LifeWorks/GROOVE/issues/357). No missing
  original was resampled. An unavailable import has its own outcome.

See the [protocol](protocol.md), [driver](../../pbs/plane_recorded.py)
and [offline comparison](check.py).
