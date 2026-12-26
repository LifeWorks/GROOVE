# Deterministic worker directory comparison

[374467](374467.log.txt) compared the 14 changed worker tables from
[9va](../9va/comparison.tsv). Of 7,822 rows, 3,562 changed. Every changed
row has exactly one extra file, `transition_matrix_time.dat`. The
[original omission](https://github.com/LifeWorks/GROOVE/issues/528)
was corrected by `c37cbbea`. Serial-compatible exports now emit the C++
time and empty section headers even when no molecule type is tracked.
[The original option comparison](../9aau/README.md) establishes the
schedule and preserves the separate terminal repeat.

The [capture](check.py) hashed 74,489 files in the changed candidate
directories. It reconstructed the historical tree signatures from all
the other files. For the two surface jobs, which do not store tree
signatures, it compared each remaining file by name and digest with
332278 and 332321 on PBS. All 15,894 new sections have increasing times
and the exact two empty headings. All other row fields agree, including
the native restart digests. See the [per-job totals](trees.tsv).

The [proof archive](proof.zip) stores both complete versions of the
tables, the directory signatures and the added files by digest. The
[original references](../9va/updates.tsv) remain unchanged. Replaying
the archive checks the stored proof. Rebuilding the capture additionally
requires the original worker directories.

```sh
python3 -B rust/reports/9abx/check.py
```
