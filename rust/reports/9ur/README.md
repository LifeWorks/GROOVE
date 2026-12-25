# Product-side encounters at a nonzero reverse index

Job 361545 on `526c30a6` passed the [archive and restart checks](protocol.md).
See the [queue](queue.tsv), [receipt](receipts.tsv), [960 frames](frames.tsv)
and [per-case summary](summary.tsv). Keep the solver differences for
[#436](https://github.com/LifeWorks/GROOVE/issues/436).

* With the reverse rate set to zero all six fields match on all
  320 frames. With a positive rate the original C++ run still has
  exactly the same six reports and ten random states as its own
  zero-rate control in all 64 pairs, 1,024 file comparisons.
  Rust records a contact in 58 of the 64 trajectories, 52 at the
  first step. All 640 positive-rate frames differ in coordinates
  and generator state, even when the sites agree.
* Among these 640 frames, 48 C++ files have a free B and C closer
  than the active 2 nm radius. With ABC there are ten at each
  reverse index, with ACB fourteen at each. The independent Rust
  trajectories have none. Neither swapping B and C in the template
  list nor placing the binding before the conversion restores the
  reverse event in this control. The [index-zero limitation](https://github.com/LifeWorks/GROOVE/issues/130)
  alone cannot account for all results.
* The Rust writer reproduced all 960 terminal native digests via its
  serial checkpoints. The 912 accepted C++ cuts preserved all six
  fields. The other 48 are precisely the sub-radius cases. Keep
  #126 separate from these site-level comparisons.

```sh
python3 -B rust/reports/9ur/check.py | diff -u rust/reports/9ur/summary.tsv -
```
