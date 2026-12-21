# P11 dynamic population comparison

This protocol precedes collection. Keep the earlier two-point, three-rule
and contact experiments. The deterministic placement and removal tests
in 9du–9dw use separate seeds.

## Models

Use A(x~L) and B(x) at (−0.5,0,0) and (0.5,0,0) nm in a 200 nm
reflecting cube. Use the point_types templates, D = 5 nm²/µs, zero
rotation, ten updates of 0.1 µs from step zero. The original pair binds
with radius 1 nm and intrinsic rate 250 nm³/µs. It dissociates at
2,000,000/s. Only the original A can be a parent. Each birth creates
one A(x~H) at radius 1.75 nm from A. A free child can be removed at
1,500,000/s. At most one birth per update, no removal in the birth step.

| Case | Free parent rate (/s) | Bound parent rate (/s) | Additional rule |
|---|---:|---:|---|
| Free | 3,000,000 | 0 | None |
| Bound | 0 | 4,000,000 | None |
| Mixed | 3,000,000 | 4,000,000 | Two children bind at 100 nm³/µs at 1.25 nm and release at 1,000,000/s |

Use each seed from 20,001 to 28,192 inclusive for both the serial and
distributed engines. Run one rank, two ranks with two Rayon workers each,
and four ranks. On four ranks checkpoint after update five and resume
from 4×1×1 into 2×2×1. Require exactly matching tables across these three
layouts. Retain every ID's presence and partner after each update, plus
the two original particles' final squared displacements. Check reciprocal
bonds, parent eligibility before births, consecutive new IDs and permanent
removals of free children only. Do not omit failed seeds or change inputs,
sample sizes, comparisons or limits after collecting measurements.

## Comparisons

| Metric by seed | Cases | Absolute margin |
|---|---|---:|
| Birth at first step | All | 0.06 |
| At least one birth | All | 0.06 |
| Total births | All | 0.15 |
| Total removals | All | 0.15 |
| Live children averaged over updates 1–10 | All | 0.12 |
| Live children at step 10 | All | 0.15 |
| Parent dimer occupancy averaged over updates 1–10 | All | 0.06 |
| Parent dimer at step 10 | All | 0.06 |
| Number of parent associations | All | 0.12 |
| Mean original particle squared displacement divided by 30 nm² | All | 0.10 |
| At least one child dimer at any step | Mixed | 0.06 |
| Number of child dimers at step 10 | Mixed | 0.06 |

Count transitions into the bound state as associations. The displacement
scale is the free diffusion expectation 6Dt at one microsecond. Compute
each mean distributed minus serial difference across the 8,192 pairs.
Use the mean plus and minus 3.3 sample standard errors of the differences
for each interval. The normal approximation with this multiplier is
conservative at the 5% family level for 32 comparisons. All intervals
must lie strictly within their respective margins. Report any failures
and visible shifts. These small-system trials do not establish behavior
for long simulations or dense spatial competition.
