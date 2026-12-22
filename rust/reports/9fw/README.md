# Deterministic rigid-body continuations across workers

The [102 scenarios](segments.tsv) at `b8b0c72e1b58d65a0a3da1613d46bc8046c03ed4`
test serial, four Rayon threads, two MPI processes, four processes
with local contacts, and hybrid placements of 2 × 2 or 1 × 4.
Each full case ends at step 10. The split moves a four-process native
state to other layouts. A separate import uses the text and generator
files from the split.

| Job | Model | Cases | Segments | Paired | Exact files |
|---|---|---:|---:|---:|---:|
| 318195 | Free and catalytic switches with shared or distinct labels | 24 | 312 | 216 | 5,040 |
| 318196 | Five edits with two batches and three label schemes | 24 | 600 | 360 | 6,816 |
| 318197 | Reordered transmission and one or two free switches | 24 | 312 | 216 | 4,608 |
| 318198 | Five small templates with closed and open transport | 30 | 390 | 270 | 5,760 |

All 1,062 worker comparisons matched the serial output for the same
input path, including the complete native checkpoint. The extra edit
prefixes change workers for each edit at step 1, then split at step 6.
The other models split at step 3. These runs use the deterministic
worker interface. No point contest or population messages were counted.

## Native and text continuation

The text reader forms relative site offsets from absolute coordinates.
77 paths differed in at least one floating-point field, with a maximum
absolute difference of 3.553e-14. The text writer saves the free list
and bond order. Nine particles in six edit cases had different ranks for
occupied sites on import. Each release appends the newly free site.
Job 318217 recorded the first rank difference on a bound pair.
318219 separately verified the ordered bond list, every free-site
permutation, the generator state, counters and all output files other
than the native checkpoint. The final archive check repeated this with
318228. The result covers the measured continuation length.

## Repeated controls

[Six earlier result tables](controls.tsv) matched byte for byte.
318201 stopped when the refactored release driver had no local site
and rate. [#221](https://github.com/LifeWorks/GROOVE/issues/221)
is corrected in `84e0d5dcc3a2d6bd3bce5ac8aa791f7a0b0fe88e`.
318203–318205 repeated 192 observed and 24 unobserved switch cases.
See [commands](../../TESTING.md#rigid-worker-replay).
