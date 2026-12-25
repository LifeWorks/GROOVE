# Restart on both sides of a conflicting fiber release

The 29 first differences in [9kr](../9kr/README.md) are local to a release
step. PBS [345472](receipts.tsv) cut every case three times at solver
`0e94f674`. [345528](review/receipts.tsv) repeated all 87 continuations
from [the saved states](cuts.zip) using driver `fc68d7ea`. Both runs
produced identical [cuts](cuts.tsv), [pair decisions](branches.tsv) and
[frame comparisons](frames.tsv). Every native continuation reproduced
uninterrupted Rust.

| C++ cut | Imports | Frames compared, including the cut | Result |
|---|---:|---:|---|
| Previous step | 29/29 | 616 | Counts, XYZ, partner IDs and generators agree. Largest center difference is 3.56 × 10⁻¹⁵ nm or less. |
| First difference | 0/29 | 0 | Every state contains a free pair inside the reaction radius. |
| Following step | 29/29 | 558 | Every frame exceeds 2 × 10⁻⁹ nm in at least one center displacement. |

The affected C++ frames contain 30 conflicting pairs. In 16 pairs
the previous distance was already below 2 nm while a member was bound.
Rust kept the incident bonds. For the other 14, restoring the previous
motion was sufficient to retain separation. One frame contributed two
pairs. At the following cut the first sample already differs in counts
for 15 cases, XYZ for 29, partner IDs for 18 and generators for 24.
This preserves #80, the original 163/192 fresh comparison and both
previous rejections. Starting before a conflict recovers the Rust
path and does not make the conflicting C++ state admissible.

See [the protocol](protocol.md) and [replay commands](../../TESTING.md#crowded-fiber-release-cuts).
