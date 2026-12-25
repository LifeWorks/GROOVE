# Fourth comparison of requested high-rate indices

[342657](342657.log.txt) saved 217 completed indices of 336508, including
all 172 rows in the [third comparison](../third/README.md) unchanged.
The [direct integrals](integrals.tsv) at k = 250,000 differ by at most
5.367276 × 10⁻⁶ from Rust and 5.367278 × 10⁻⁶ from the refined grid.
All pass the 1.1 × 10⁻⁵ comparison. [342693](review/342693.log.txt)
replayed both tables from [rows.zip](rows.zip) at `c75b437f`.

[Five request streams](history.tsv) have started. The first completed
history uses seed 2 and 102 calls. Its step-3 return reports agreement
on counts, final XYZ and generator states 4 to 10. Archive the completed
histories independently. This snapshot verifies the integrals only.
Keep [#222](https://github.com/LifeWorks/GROOVE/issues/222) open.
