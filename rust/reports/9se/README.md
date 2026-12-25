# Locate the 65 delayed changes after #412

Both [353335 and 353396](receipts.tsv) reproduced each input digest.
The old diagnostic assumed a constant number of lines per particle.
Disregard its last two [slot columns](original.tsv) (#413). The
corrected driver `0f75a50b` uses the existing record reader and checks
all four distinct particle types. Its [new slot pairs](fields.tsv)
remain in order. The two jobs agree on all 130 line differences and
their locations. No reaction line changed.

Each case added recorded lifetimes on template line 191 and increased
the first matrix entry on line 208. Across the 65 rows, including
repeated origins, there were 75 extra lifetime entries and a combined
matrix increase of 297. See [write_table](../../src/export_assembly.rs)
and the [same-step comparison](../9sf/README.md).

```bash
python3 -B rust/reports/9se/check.py | diff -u rust/reports/9se/summary.tsv -
```
