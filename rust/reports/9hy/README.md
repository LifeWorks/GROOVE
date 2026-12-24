# Add a partner to an existing release action

Solver `b983f40e8fab3870d9665649329e49206c06df9e` keeps each
existing declaration in order when a new product uses its label. This
applies to active rates and to earlier rates needed for the probability
of a pending encounter. E starts bound to S. At step 1 the solver adds
14 F and changes E's rate in both file orders. At step 3 it chooses E
release, an independent change or a new binding to F or G. At step 5 it
adds 14 G. Both additions use Rust placement. An S change or removal
can be triggered by E, F or G, with the F binding in reverse order.

330335 passed 745 serial checks and 330336 passed 643 functional checks
with overlap. The [summary](summary.tsv) and [receipts](receipts.tsv)
preserve six separate grids. All use both actions, two file orders, four
rate choices and four seeds. See [reproduction](../../TESTING.md#adding-point-partners).

| Grid | Rust | C++ parent | C++ return | First action after F or G |
|---|---:|---:|---:|---:|
| [330338, 7 nm box](narrow_box.tsv) | 64 | 0 | 0 | 32 |
| [330339, radius 4.5 nm](narrow_sphere.tsv) | 64 | 0 | 0 | 32 |
| [330340, 70 nm box](wide_box.tsv) | 64 | 64 | 64 | 0 |
| [330341, radius 45 nm](wide_sphere.tsv) | 64 | 64 | 64 | 0 |
| [330342, lower mobility in 7 nm box](slow_box.tsv) | 64 | 64 | 64 | 20 |
| [330343, lower mobility at radius 4.5 nm](slow_sphere.tsv) | 64 | 64 | 54 | 20 |

Every completed row verifies the step 1 prefix against the simultaneous
edits, the step 5 addition both directly and through an immediate save,
and a native split at step 7. Six Rust serial text imports must recover
counts, labels, scheduled and final coordinates and the random state.
The two orders and two actions have the same partner trace for each
mode and seed. Dots denote free S, letters the partner, X the result.
The column `layout_at_5` records the checkpoint just after the second
addition. The archive contains 96 v47 checkpoints at that step.

The initial C++ job reported both centers outside the small domain
before the first step, as in [#214](https://github.com/LifeWorks/GROOVE/issues/214).
Its reported Rmaxlimit was 33.8634 nm. [#255](https://github.com/LifeWorks/GROOVE/issues/255)
retains the missing C++ returns. The wider controls change the domain
only. The lower mobility controls use 0.1 instead of 10 in all three
components of D, leaving the original dimensions and reaction rates
unchanged. Of 64 C++ sphere returns at lower mobility, ten ended without
a complete suffix. All ten have a removal after an F or G association
in the Rust trace, consistent with the scope of
[#253](https://github.com/LifeWorks/GROOVE/issues/253). All other
returns match counts, observables, final XYZ and all five RNG samples.
Keep the three nonzero job exits and the unmodified original inputs.

Use [the queue records](queue.tsv) and [live choices](scheduling/decisions.tsv)
to identify the solver, driver and resources of each submission.
The [archive check](check.py) verifies the 384 case keys and decisions.
