# Returning soluble point conversions to C++

[349380](receipts.tsv) used [9qx](../9qx/README.md) and
`6df55001c2f82cf7263a49c9d181e480419db04a`. The [protocol](protocol.md) fixes
the original reader for each [9qw](../9qw/README.md) producer.
An empty folder received the appropriate checkpoint and matching
stream for each [return](return.tsv).

All 1,440 original C++ saves reproduced all 7,200 subsequent
site, position, label and generator rows in the same C++ program.
All 1,440 Rust saves were consumed. With the corrected controls,
all 3,600 subsequent state, label and generator rows match the
Rust path, with 3,049 exact poses and a maximum component error
below 4.45e-16 nm. The original controls have 3,560 of 3,600
matching state and label rows, 2,554 exact poses and 3,014
matching generators. See the separate [reader totals](summary.tsv).
These overlapping suffixes measure restart compatibility.
Do not use them as independent statistical trials.

```bash
python3 -B rust/reports/9qz/check.py | diff -u rust/reports/9qz/summary.tsv -
```
