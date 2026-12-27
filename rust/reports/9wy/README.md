# Why the final four planar returns differ

PBS [366409](receipts.tsv) ran the [registered comparison](protocol.md) on
[306df8a1](queue.tsv). The [incoming cuts](stock.tsv) pair the original
9ud trajectories by declaration order, model, seed and iteration. All 360
pairs from 36 active and zero-rate paths agree, including raw nondeclaration
records and the generator. The only changed parameter is the reverse rate.
The corresponding zero-rate imports and all 1,620 later frames agree with
Rust. The original [9ue strict table](../9ue/summary.tsv) retains 306/360
states and 132/360 poses from active starts. Of the active cuts, 354 were
readable. The later steps agree on 1,494/1,566 states, labels, totals and
bins and 642/1,566 poses and generators. The other six cuts contain free
pairs closer than the declared radius ([#436](https://github.com/LifeWorks/GROOVE/issues/436)).

Every [remaining resident difference](resident.tsv) in
[#449](https://github.com/LifeWorks/GROOVE/issues/449) occurs at step ten,
seed 1, two declaration orders, two reactivation cuts. The four incoming
step-nine states are UPUU with `byC=2`. Active Rust changes the second B
from P to U and reduces `byC` to 1. This reproduces the saved Rust paths
to 2.23e−15 nm. Stock C++ leaves UPUU and 2 and differs by up to 2.88 nm.
Disabling only C's reverse channel in the diagnostic continuation of the
same cut reproduces C++ in all five fields, at most 2.23e−16 nm. The
[log](366409.log.txt) retains both comparisons.

## Independent checks and decision

* [9vw](../9vw/README.md) and [9vx](../9vx/README.md) separate partner
  listing, index and rate. Opening index zero alone changes none of 32.
  Selecting the single rate changes eight of 32. With the product listed,
  index one and equal rates, the four physical paths agree with active Rust.
  Two free-first labels still differ. [The reverse observable lookup](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/perform_bimolecular_state_change_box.cpp#L406)
  uses the forward relative index in the reverse list. Keep
  [#453](https://github.com/LifeWorks/GROOVE/issues/453) open and retain
  [#452](https://github.com/LifeWorks/GROOVE/issues/452)'s incomplete 19/32
  joint diagnostic and exit 1. No conclusion requires the unfinished rows.
* [9wx](../9wx/README.md) explains all 792 affected suffix frames in the
  other direction. [9vu](../9vu/README.md) retains the strict bulk 768/768,
  plane 764/768 and 1,536/1,536 cross-format Rust counts after fixing #448.
  [9vv](../9vv/README.md) verifies the 352 owner segments and
  [9vz](../9vz/README.md) the 3,008 observations with actual MPI and hybrid
  imports. These last checks concern continuation and ownership.
* Keep the physically enabled reverse channel and [signed observable](../../src/binding.rs#L863)
  in production. The original selector omits it at both tested reverse
  indices. The selection and observable issues remain open upstream.
  W08 concludes only the diagnosed paths. W09 covers other layouts, and W11
  covers import and exchange outside these cuts.
