# Archived planar queries and two-anchor constraints

PBS [366565](receipts.tsv) used [c645685d](queue.tsv) and the
[archived evidence reader](../../pbs/retained_evidence.py). See the
[log](366565.log.txt). No new random paths or quadrature samples were taken.

## W07, high association rates

The four archived [9tr tables](../9tr/README.md) match all four hashes
from [362312](../9ua/tables.tsv). Of 3,720 interpolation requests,
1,724 belong to original-rate returns. Each request matches a measured
radius and value from the 708 initial and 286 on-demand direct integrals
([336508, 344940 and 344986](../9jq/README.md)). No request falls on the
62 unmeasured radii. The diagnostic C++ interpolator and both Rust paths
match across 32 starts, final counts, 224 recorded XYZ frames and seven
subsequent generator states per start. The original-rate subset has 16
returns and 112 generator states.

| Effective rate | Calls | Distinct used | Direct values | Outside direct criterion | Independent values within criterion |
|---:|---:|---:|---:|---:|---:|
| 247.0475 | 1,980 | 314 | 352 | 4 | 352 |
| 250,000 | 1,676 | 290 | 290 | 0 | 352 |
| 2,500,000 | 64 | 2 | 352 | 0 | 352 |

[Rows](grid.tsv) use zero-based indices. The four original deviations
beyond 1.1e−5 at 165, 210, 215 and 290 were queried 2, 6, 12 and 8 times.
Keep [#243](https://github.com/LifeWorks/GROOVE/issues/243) and
[#229](https://github.com/LifeWorks/GROOVE/issues/229) open. The independent
[unbound-density integrals](../9hr/README.md) meet the original criteria
for all 1,056 rows, including these four and all unrequested radii. The
512-to-1,024 subdivision change is below 1e−8 and the absolute difference
from Rust below 1e−9. The physical probabilities are in [0,1] and decrease
with separation. Finite numerical agreement follows from those independent
integrals and from the recorded decisions. It requires no adjustment to
the original tolerance. Preserve [all 16 stock timeouts](../9fp/timeouts.tsv)
of 3,600 seconds under [#222](https://github.com/LifeWorks/GROOVE/issues/222).
Only the diagnostic interpolation path completed these reference returns.

## W10, dual captures

The [full-precision sites](poses.tsv) reproduce all five original
[first differences](../9eo/geometry.tsv) and the [derived constraints](constraints.tsv).
The strict trajectory count stays 27/32. All counts and MT states agree.

* Sphere seed 99, both spacings, step seven. The x values
  42.28877649989662 and 42.28877650015111 straddle the rounding midpoint
  42.2887765. The maximum component difference is below 4e−10 nm.
* Plane seed 1 at 1.35 nm, step four. The original 0.0010715972466073254
  nm vertical offset produces a length of `hypot(1, offset)` =
  1.000000574160165 nm after leveling ([#183](https://github.com/LifeWorks/GROOVE/issues/183)).
  Rust levels the tips before imposing the distance. The two heights agree,
  the bond is 1 nm and both right angles hold. The [legacy correction](../../src/legacy_assembly.rs)
  retains the mass center and is confined to an unmarked, level, doubly
  attached rod pair with a gap consistent with the capture heights.
* Sphere at 1.8 nm, seeds 832 and 23, steps nine and three. C++ restores one
  anchor to 70 nm while the other reaches 69.99285778 or 69.99285981 nm
  ([#181](https://github.com/LifeWorks/GROOVE/issues/181)).
  [Rust alignment](../../src/sphere.rs) uses a 1 nm chord with midpoint
  radius `sqrt(70² − 0.5²)`. Both anchors satisfy the radius, both legs
  are parallel and perpendicular to the bond, and the distance and angular
  residuals are below 1e−12 in the measured units. A supported legacy
  import retains the measured spherical pose.

[317607 and 317614](../9eo/README.md) verified all 32 starts, 96 returns,
96 early imports, six post-join imports and 102 native continuations,
including bounds on later printed differences. Keep the raw exits of
317593 and 317599 and the original failing groups. The assessment is
specific to these dual-capture models.
