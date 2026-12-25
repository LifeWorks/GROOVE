# Original-rate planar continuations

On December 25 at 00:05 CST [336508](receipts.tsv) completed all
16 returns in 2 h 49 min 49 s on four CPUs. It ran the [registered
protocol](protocol.md) at `f50b965d` with the two C++ interpolation
routines reading a shared table. It used the original quadrature
objects, direct integration tolerances and the [9jo inputs](../9jo/README.md).
The 708 [starting values](rows.tsv) were 352 rows at 247.0475, four
at 250,000 and 352 at 2,500,000. Each additional value was calculated
only when a trajectory requested it.

| Step-3 C++ restart from Rust | Cases | Lookups at 250,000 | Lookups at 2,500,000 | Equal counts and final XYZ | Equal generator states |
|---|---:|---:|---:|---:|---:|
| History | 8 | 840 | 0 | 8 | 56 |
| Release | 8 | 836 | 48 | 8 | 56 |

For each input, both edit orders agree on all eight time and count
records, the final coordinate file and the seven subsequent generator
states. The [terminal checks](terminal/returns.tsv) retain 1,724
row lookups for 862 interpolation pairs. The [terminal outputs](terminal/completed.zip)
contain intermediate coordinate frames. The comparison against the
Rust target uses the final coordinate file. The two edit orders also
match each other on the recorded C++ trajectories.

[344940](terminal/344940.log.txt) reconstructed the comparisons from
the producer. [344986](terminal/review/344986.log.txt) independently
repeated the entire terminal check using Git at `962b41f8`.
All [286 new values](terminal/integrals.tsv) meet the pre-existing
absolute tolerance of 1.1 × 10⁻⁵ against both Rust and the refined
reference. The maximum differences at index 32 were 5.367276 × 10⁻⁶
and 5.367277 × 10⁻⁶ respectively. The trajectory requested 290 of
352 indices at 250,000 including the four previously computed rows.
This is a trajectory-driven sample.

The [eight cumulative snapshots](summary.tsv) preserve every earlier
value. The [early](early/README.md) and [middle](middle/README.md)
returns are included in the 16. Use the [row archive](terminal/rows.zip)
and [raw log](336508.log.txt.gz) with the [completion table](finished.tsv).
Some progress lines are interleaved under #302. The [sorted results](results.tsv)
and raw outputs agree. The [fifth snapshot](fifth/README.md) retains
the original #317 failure. See the [reproduction commands](../../TESTING.md#original-planar-returns).

Keep [#222](https://github.com/LifeWorks/GROOVE/issues/222) open for
the original executable's time to solution. The 16 previous one-hour
failures remain recorded. Keep the [moderate-rate exceptions](../9hq/README.md)
under #229 and #243, the [high-rate table](../9hs/README.md), and
the statistical outcome of #208 separate.
