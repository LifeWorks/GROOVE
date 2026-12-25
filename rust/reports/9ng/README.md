# Diagnostic for signed survival after a certain conversion

[347940 and 347942](receipts.tsv) compare solver `d2ab6ba9` and
driver `f746c35c`. The 24 [stock rows](stock.tsv) reproduce 347917.
On step two C++ saves a negative survival in every start. When the
same pair has a third reaction, all 12 step-three records have a
negative weight and survival greater than one. The [stock contacts](stock_contacts.tsv)
retain those measurements under [#369](https://github.com/LifeWorks/GROOVE/issues/369).

The [diagnostic patch](../../pbs/saturated_reference.py) changes only
a PBS copy of the reference. It skips recording a certain encounter
after making the selection. All 24 starts match counts, labels,
XYZ and 240 RNG states, including the 12 third transitions to R.
All 24 returns agree. The [diagnostic table](summary.tsv) and
[contacts](diagnostic_contacts.tsv) are separate from the original
12 discrepancies. [check.py](check.py) verifies unchanged Rust
digests, imports and both sets of signed measurements.
