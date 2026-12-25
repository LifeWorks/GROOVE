# Projected sites with a different substrate rate

Solver `d2ab6ba9` reuses the stored survival with the current radial
density. It permits a finite threshold above one for live selection,
then removes the certain encounter. [347916](receipts.tsv) passed 30
directed tests. [347932 and 347933](ci/receipts.tsv) passed 865 serial
and 753 functional checks. [347921 and 347923](series/receipts.tsv)
reproduce all four 9na tables byte for byte.

[347917 and 347919](rates/receipts.tsv) verify all 48 native cuts,
48 serial splits and 48 original imports. Stock counts, labels,
trajectory and return agree in 36 of 48 starts. All 24 controls at
10000 now pass. At 10 the two-transition models agree through Q,
while the remaining 12 proceed to R only in Rust. The [offline
table](summary.tsv) preserves the split. See [9ng](../9ng/README.md)
for the original negative survival and the independent diagnostic.
