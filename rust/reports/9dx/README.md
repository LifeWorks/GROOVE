# Paired dynamic population measurements

The [protocol](protocol.md) was fixed in `981326f` before sampling.
PBS 317348 ran `a09ee05` with identical [per-seed output](metrics.tsv)
on one rank, two ranks with two workers each, and four ranks changing
grid at step five. Count each of the 24,576 paired observations once.
The serial and distributed engines use different random streams.

All [32 intervals](intervals.tsv) are strictly inside the prespecified
equivalence margins and include zero. The table shows mean child counts
after ten updates and their paired differences.

| Case | Serial | Distributed | Difference | Interval |
|---|---:|---:|---:|---|
| Free | 1.02380 | 1.02649 | +0.00269 | [−0.05326, +0.05863] |
| Bound | 0.69031 | 0.69861 | +0.00830 | [−0.04381, +0.06041] |
| Mixed | 1.59644 | 1.61780 | +0.02136 | [−0.03856, +0.08128] |

In Mixed the distributed mean removal count was lower by 0.03723,
with difference interval [−0.08858, +0.01412], inside ±0.15. The
probability of forming any child dimer was 0.07556 in serial and
0.07666 on the spatial owners. These measurements concern one parent,
short trajectories and at most one birth per update. See [9dw](../9dw/README.md)
for simultaneous placement checks.

## Reading the data

Each line starts with case and seed, then 12 integers from serial and
12 from distributed. The first ten in each set are step snapshots. For
ID i use the five bits starting at bit 5i, with the least significant
bit numbered zero. Zero means absent. The low bit denotes presence and
the remaining four bits encode the partner ID plus one or zero for a
free site. IDs 0 and 1 are the original pair. The last two integers
encode their squared displacements in nm² as binary64 bit patterns.
The [comparison](compare.py) checks parent eligibility, identities and
reciprocal links before computing the intervals.

317349 repeated [9dt](../9dt/README.md) on the same revision after
sharing the paired driver. All three tables and 20 intervals matched
the earlier files exactly. 317354 at `9e4f70b` verified both experiments
against their original outputs. See [commands](../../TESTING.md#paired-population-statistics).
