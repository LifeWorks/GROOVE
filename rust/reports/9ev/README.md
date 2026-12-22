# Reflection distance on a small surface

On `71a3423d2c5209123b0be45f2ef471a3076fba45` the serial rod
solver adds the three Cartesian diffusion terms in the same order as
the serial RS3D table. It multiplies the numerator by the radius before
the division. These last-bit differences affect the bend of the short
carrier arm in a later capture. The ordinary assembly mode is unchanged.

The three [9eu](../9eu/README.md) jobs were repeated with exactly
the same cases. 317779 covers 72 histories, 317777 covers 72 faster
releases and 317778 covers 128 placement cases. 317782 measured
each of the [314 saved cuts](offset.tsv), including the first peak
and first subsequent refill where present. 317791 verified the raw
results. Follow the [PBS commands](../../TESTING.md#limited-surface-capacity)
to repeat the comparison.

| Largest separation in nm | 9eu | 9ev | Cuts with smaller error |
|---|---:|---:|---:|
| Direct trajectories | 3.624e-12 | 1.121e-14 | 66 |
| Import of unmarked C++ file | 3.624e-12 | 1.121e-14 | 68 |
| C++ reading Rust export | 5.250e-13 | 3.553e-15 | 12 |
| Return against C++ self read | 3.624e-12 | 1.121e-14 | 68 |

Each separation covers all explicit centers and tips for the applicable
time span. The direct comparison repeats on both cuts of a single
history. No separation increased, including the carrier comparison.
The highest carrier difference is 8.882e-16 nm. Rust reading its own
serial export still agrees at full precision. Counts, printed frames,
events subject to #191, MT and native continuation pass throughout.
68 saved cuts and 51 final snapshots have new bytes. The updated
files reproduce their own uninterrupted results exactly.

[9ew](../9ew/README.md) repeats the 75 cluster controls and the
earlier exchange and sequence regressions on this same revision.
