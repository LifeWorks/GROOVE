# Contact direction and release coupling on both serial writers

Solver `e3c3b949` was fixed for both comparisons. PBS 360368,
360376 and 360384 with driver `f080a8e0` did not finish the tables.
[Issue #435](https://github.com/LifeWorks/GROOVE/issues/435)
records the original heading with a trailing space. `7a1bbe54`
reads the complete heading and preserves all comparison criteria.
Jobs 360415, 360417 and 360420 completed every table and each
returned **1**. See [the summary](summary.tsv) and [full decisions](fixed).

All 1,080 fresh frames have the correct coupling indices in both
records, probability and class accounting. Each of 1,080 Rust
prefixes returns the uninterrupted final bytes via both native and
serial text. All 1,074 accepted C++ cuts preserve states, partners,
coordinates, counters and generator. Their direct returns agree with
both Rust re-exports from that same cut. The other six are the
first `both-1` frame in each order with an active reverse conversion.

- For one-way and zero reverse, 720 fresh and 3,240 subsequent frames
  all agree in the six measured fields. Each direction has 12 differing
  copy-number files. The switch-only control at step one records
  A=2, B(U)=-1, B(P)=1 on the stock side. Its actual three sites
  instead give A=1, B(U)=1, B(P)=0. Keep
  [#126](https://github.com/LifeWorks/GROOVE/issues/126).
- With an active reverse direction the independent state decisions
  agree in 306/360 fresh frames and 1,494/1,566 later frames. Positions
  and generator agree in 132 and 642 of these frames respectively.
  Preserve [#130](https://github.com/LifeWorks/GROOVE/issues/130)
  and [#402](https://github.com/LifeWorks/GROOVE/issues/402).
  In three of the six refusals the contact has reverse index one.
  [#436](https://github.com/LifeWorks/GROOVE/issues/436) records
  B and C free at 1.9323290488567342 nm, with a 2 nm radius.
  [9uf](../9uf/protocol.md) tests both original-reader paths.

```sh
python3 -B rust/reports/9ue/check.py | diff -u rust/reports/9ue/summary.tsv -
```

This rechecks the archived table accounting. The strict PBS criteria
remain unchanged. Retain all three nonzero decisions when reproducing
these comparisons on another version.
