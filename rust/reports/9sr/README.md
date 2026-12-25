# Restoring the free subtotal from independent observations

[356122](356122.log.txt) on `39a71a64` with driver `6b00efd7` used
two unmodified archives at [the same 640 cuts](free.tsv). Without
the independent record all 240 ambiguous cuts still require PS1.
With it, 231 additional cuts and the 392 earlier ones passed the
immediate return, native and text continuations. All 17 refusals are
the [known overlaps](../9rs/refused.tsv), including nine of the
ambiguous cases. Each recovered subtotal was checked against a
continuation carrying separate labels. See [details](exchange.tsv)
and the [per-order summary](summary.tsv).

Of 2,781 later frames compared with the original program, 2,334 match
on state, 1,160 on position, 2,320 on labels, 2,573 on association
counts and 1,187 on random stream. These comparisons are distinct
from reproducibility across Rust restart paths. [356049](356049.log.txt)
and [356059](356059.log.txt) passed 930 serial and 809 release tests.

```bash
python3 -B rust/reports/9sr/check.py | diff -u rust/reports/9sr/summary.tsv -
```

[9ss](../9ss/README.md) tests these origins on MPI.
