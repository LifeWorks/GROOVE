# Repeated capture and release on a shared implicit surface

The [driver](../../pbs/surface_cycles.py) runs 48 independent ten-step
histories. A, B, C and D have either one or four copies each. Their
soluble pair rates are zero. Each type has one surface site. All four
use the same capture rate. The three profiles use rapid release for all
types, mixed rates with D held, or alternating held and rapidly released
types. Seeds 123, 61, 17 and 23 are shared across the 11,900-site plane
and the 3,300-site sphere of radius 70 nm. No event is forced.

The last solver change is `b5557babfdfa1c00bc6ce916b0ac0adec05c7043`.
The independent controls use `730ff3181dc3d4aa4206fc268f8c0299dff9685b`
and the unchanged serial reference from 316507. The [raw check](measure.py)
reconstructs the occupancy at each step from individual IDs and actions,
compares it with the four product counts and checks conservation of every
site. It also checks both 0.1 nm legs, all ten random states and the
absolute molecule and site coordinates from the numbered serial files.

| Geometry | Captures | Releases | Repeat captures | Printed XYZ matches | Native suffixes | Rust serial reads | C++ to Rust | Rust to C++ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Box | 724 | 595 | 488 | 23/24 | 72/72 | 72/72 | 69/72 | 72/72 |
| Sphere | 714 | 571 | 478 | 24/24 | 72/72 | 72/72 | 72/72 | 71/72 |

All 48 direct runs and all continuations agree on species counts and
MT states at each step. Native suffixes after steps 1, 4 and 7 reproduce
each final native file byte for byte. The serial columns compare each
reader with the uninterrupted run of the writer. The final job also
replays 144 old v10 suffixes against the earlier native files and
144 original C++ restarts against the continuous C++ runs.

* [#191](https://github.com/LifeWorks/GROOVE/issues/191) covers all 724
  missing planar BOND records in the serial reference. All 595 planar
  BREAK records match in order. On spheres the full 1,285 records agree.
* [#192](https://github.com/LifeWorks/GROOVE/issues/192) concerns repeated
  spherical captures. On the final revision every molecular and site
  coordinate agrees in the ten numbered files for all 24 spherical runs.
  All 72 Rust self reads and 72 imports of the original C++ files preserve
  those positions. The 72 C++ returns agree with the corresponding C++
  self restarts, including the exception below.
* [#193](https://github.com/LifeWorks/GROOVE/issues/193) changes a printed
  planar position at step 9 for box-1-held-123. Across the plane the largest
  direct distance between corresponding points is below 5e-8 nm. In this
  revision the box writer uses a representative virtual position at the
  floor. The error column excludes the dummy, whose difference is separate.
* [#194](https://github.com/LifeWorks/GROOVE/issues/194) is visible when
  C++ reads its own step 4 for sphere-4-mixed-123. Step 9 prints the first
  A center at 69.173170 instead of 69.173169 nm along x. The largest
  separation over this suffix is 3.26e-8 nm. Importing the same original
  into Rust reproduces the continuous trajectory.

## What changed in the serial comparison

| PBS job | Change | Spherical direct XYZ | All comparisons exact |
|---|---|---:|---:|
| [317661](317661.tsv) | Baseline 2bed265 | 0/24 | 23/48 |
| [317663](317663.tsv) | Shared carrier, absolute rotations and v41 | 17/24 | 39/48 |
| [317666](317666.tsv) | Moving tangent frames for attached sites | 21/24 | 43/48 |
| 317669 | Carry the reflected component center into the next move | 24/24 | 46/48 |
| [317670](317670.tsv) | Same solver, additional native and C++ self controls | 24/24 | 46/48 |

Each row is a strict test with exit 1. The two remaining exceptions
are retained in the tables. The earlier pilot 317660 omitted the C++
round trips. The [archived check](check.py) verifies the expected
differences and every column shared by 317669 and 317670. Jobs 317668,
317684 and 317685 generated the comparison tables on compute nodes.

For `--serial-neighbors` with supported nonspinning spherical rods,
v41 stores the carrier center and site. The field following the model
fingerprint identifies the wrapped layout, 10, 11 or 40. The original
program rounds the mass center before adding the same reflection to the
center and to the molecule. Recomputing the mass center after reflection
can change the following tangent frame. When this occurs v42 also stores
the affected single attached components. The 72 cuts include 46 v41
and 26 v42 files. A retry keeps the center corresponding to the accepted
molecular pose. Earlier native files without a carrier retain the
relative-coordinate path. The [mixed-release fixture](../../tests/fixtures/surface_add/mixed.inp)
and step 3 files are from sphere-1-mixed-123 in 317666. The input omits
comments and blank lines. C detaches on step 7 and binds on step 9.

## Dense spherical clusters

Jobs 317680 and 317682 repeat [9eq](../9eq/README.md) with the original
reference. Jobs 317681 and 317683 repeat the diagnostic with partner
reflection under #185. The original still has 19 first-frame overlaps
and one residual conflict after pair fallback (#32 and #187). Among the
remaining 55 rings, the diagnostic matches every printed coordinate,
species count, MT stream and fallback count. The largest component
error is below 1.1e-19 nm in the [numbered data](geometry.tsv). These
55 cases include 284 natural fallbacks in 34 configurations. Jobs 317680,
317681 and 317682 exit 1 at the strict all-cases comparison. The 24
threshold cases in 317683 pass unchanged. Both policies preserve rod
lengths, free-site exclusion and the outer wall in all 75 configurations.

See the [replay commands](../../TESTING.md#four-type-surface-turnover).
