# A rate edit must keep the original reaction order

[353040](353040.log.txt) on `fb8cc61c` and [353199](353199.log.txt) on
`a434f77b` used driver `2815910b`. Both returned 1. In 1,024 rows the
two original inputs have 96 ambiguous cuts and 10 overlaps after counting
each delay. Keep these 106 outside the 918 accepted comparisons.

The old solver grouped pairs ahead of free actions when recompiling
after a rate edit (#412). At 570 accepted origins the text reader then
rejected an original site or reaction number. The fix numbers the merged
declarations before splitting them into the two lists. All 918 accepted
paths agree at both edits and step ten on the native file, text and GSL.
They cover 5,982 subsequent steps and 843 origins retaining history.

The initial protocol counted any change to a combined section as a
failure, including updated transition statistics after advancing two
steps. Of 592 initial differences, 570 had reordered declarations and
22 only differed after advancing. The corrected solver has 65 delayed
differences. See [the exact lines](../9se/README.md) and the
[equal-step comparison](../9sf/README.md) resolving #414.

[353201, 353202 and 353200](receipts.tsv) passed 925 serial, 805 release
and 67 spatial tests respectively, with overlap. See also the
[unchanged distributed edits](../9sd/README.md).

```bash
python3 -B rust/reports/9sc/check.py | diff -u rust/reports/9sc/summary.tsv -
```
