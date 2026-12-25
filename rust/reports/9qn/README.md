# Why the native and text rigid coordinates differ

[349242](receipts.tsv) at `8eb74cd4` checked the exact
[56 streams](streams.zip) against [349239](../9qm/README.md),
captured them and repeated the comparison from the archive.

The native save records offsets. The [text writer](../../src/export_assembly.rs)
adds each offset to the center and the [reader](../../src/legacy_assembly.rs)
subtracts the center. At all 14 cuts the centers match exactly.
The calculation `(center + offset) - center` reproduces all 84
changed scalar offsets. Across [289 member rows](summary.tsv),
the largest absolute center or site difference is 1.78 × 10⁻¹⁵ nm
and the largest offset difference is 1.61 × 10⁻¹⁵ nm. Each time,
particle ID, template, complex ID, site state and partner matches.
Complex JSON coordinates and bond definitions agree. The maximum
quaternion component difference accounting for sign is 4.03 × 10⁻¹⁶.
The strict hash differences recorded in 9qm remain visible.

```bash
python3 -B rust/reports/9qn/check.py rust/reports/9qn/streams.zip | diff -u rust/reports/9qn/summary.tsv -
```
