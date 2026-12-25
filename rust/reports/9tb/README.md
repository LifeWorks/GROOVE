# Disambiguating isolated sheet encounters at restart

Solver `3eb95af9` uses final positions only for two isolated planar
partners where the other reaction history would require contact.
In [9sy](../9sy/README.md), seed 3 at step 9 has a center separation
of 7.35159526 nm for both reaction orders, beyond the 2 nm radius.
PBS 357181 now accepts both and matches the last original frame in
all five fields. The comparison with 9sy changes exactly these rows.

All 160 Rust cuts resume identically. For the 141 accepted stock cuts,
the 614 following frames agree on 585 states, 377 poses, 579 labels,
614 association counts and 377 GSL records. The other 19 original
poses overlap (#402). PBS 357183 matches both [9sw](../9sw/README.md)
mixed tables byte for byte. Both strict comparisons keep exit 1.
PBS 357184, 357189 and 357195 passed 69 distributed, 932 serial
and 811 release tests.

```sh
python3 -B rust/reports/9tb/verify.py
```
