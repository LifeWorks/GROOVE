# Competition for the last implicit site

The [PBS comparison](../../pbs/surface_capacity.py) places four copies
each of A, B, C and D near a 12 by 12 nm plane or a sphere of radius
5 nm. There are 16 rods and only one, two or four available sites.
The soluble on rates are zero. The rods diffuse at 0.25 nm²/µs and the
surface template at 0.025 nm²/µs. Each history spans ten 0.1 µs steps.
No reaction is forced. These controls complement the larger reservoirs
in [9et](../9et/README.md).

| Cases | Direct job | Exchange job | Histories | Captures | Releases | Full cuts | Refill cuts |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Original rates](small.tsv) | 317754 | 317761 | 72 | 60 | 3 | 12 | 3 |
| [Accelerated release](turnover.tsv) | 317753 | 317759 | 72 | 75 | 58 | 11 | 38 |
| [One site, 64 seeds per geometry](placement.tsv) | 317752 | 317760 | 128 | 26 | 1 | 26 | 1 |

All 272 histories match the original counts, printed coordinates and MT
at each step. Each run saves the first maximally occupied step between
1 and 9, then the first subsequent step with greater availability if it
occurs before the end. All [314 cuts](cuts.tsv) match on those measures
through native and serial restarts. The 311 v41 and 3 v42 native cuts
reproduce the final native file byte for byte. All marked Rust self reads
match at full recorded precision. The largest separation between
corresponding points in the serial comparisons is 3.624e-12 nm on this
revision. A refill is a newly available site. These short controls
contain no repeated capture of the same rod. See [9er](../9er/README.md)
and [9et](../9et/README.md) for repeated captures.

## Changes and independent controls

The [job history](history.tsv) records each reference result, revision,
strict score and table digest. 317731 rejected an incompatible initial
mobility choice. 317732 established the small compatible control. In
317733 just 15/72 histories matched all three criteria.

* [#196](https://github.com/LifeWorks/GROOVE/issues/196) skips surface
  candidates only when the search starts full. The remaining candidates
  still visit a site taken during this selection pass. 317734 increases
  exact MT histories from 45 to 57.
* [#197](https://github.com/LifeWorks/GROOVE/issues/197) rounds the
  carrier complex mobility to 0.03 for the initial motion and sharing
  of the rotation. 317736 improves the joint score to 48/72.
* [#198](https://github.com/LifeWorks/GROOVE/issues/198) uses that
  rounded mobility for capture search and its kernel. A gap of
  2.207368 nm lies between the old 2.2 and corrected 2.20748 nm cutoffs.
  317738 gives 36/36 in the plane and 18/36 in the sphere.
* [#195](https://github.com/LifeWorks/GROOVE/issues/195) applies the
  ordered scan of all destination sites before translating seeded poses
  to the supplied centers. 317739 passes 72/72. 317741 and 317742
  extend the grid to 128 additional seed cases and 72 faster releases.
* [#199](https://github.com/LifeWorks/GROOVE/issues/199) removes carrier
  drag from the rounded bound complex for single rods in a multi-type
  model. 317749 passes 72/72 and 317750 improves the seed test to 120/128.
* [#200](https://github.com/LifeWorks/GROOVE/issues/200) accounts for the
  first serial slot in both placement directions without assigning a new
  rod ID. The three direct jobs on `2de51f1d48314fb8b33fc80238c22109a2266423`
  pass all 272 cases.
* [#201](https://github.com/LifeWorks/GROOVE/issues/201) distinguishes
  the carrier template from its rounded complex. 317756–758 failed at
  the unmarked import in every history. `380463a10f2b5c5348cba0f0b8d756c056c31b1d`
  writes the rounded value and reads both complete mobility vectors.

[Regression checks](regression.tsv) include the earlier 317743–746
controls and six [permanent cases](../../tests/surface_add/capacity.rs)
on `c348e870436cf6bc10323a1769f49281b5cf1e06`. 317762 and 317763 pass
680 serial checks and 589 functional tests with overlapping coverage.
317764–767, 317769–772, 317774 and 317775 retain earlier scores,
including #179 and #194. The changed native hashes on some exchange,
sequence and prefix cases are recorded. Counts and comparison outcomes
stay the same.

317768 measured a 6.66e-16 nm difference and stopped at the initial
bit-for-bit assertion. 317773 records all distances and still requires
exact native, printed, event and MT comparisons. As in earlier reports
the original plane omits BOND rows (#191). All its releases are checked.
See [the reproduction commands](../../TESTING.md#limited-surface-capacity).

317781 verified the raw runs, six fixtures, legacy mobility vectors and
all 18 regression controls against the archived tables. The [next
comparison](../9ev/README.md) changes the order of operations for
the reflecting offset on this same set of histories.
