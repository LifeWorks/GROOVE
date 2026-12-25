# First divergent mixed-fiber releases

[335918](335918.log.txt) ran Rust `42c7d46` with driver `29a4add`
on the same 120 starts as [316454](../dbaf1815b0f3/README.md). Every
first difference in printed XYZ, counts and random state is unchanged.
The strict result remains **105/120**. All 15 differences occur among
the 40 rapid-release starts. [#80](https://github.com/LifeWorks/GROOVE/issues/80)
remains a serial compatibility difference.

[335949](335949.log.txt) applied the [registered checks](protocol.md).
[335959](335959.log.txt) repeated them from the repository alone.
The [full distance table](free.tsv.gz) retains the two endpoint IDs
and every eligible distance in each saved frame. The frame counts
exclude time zero. A frame can have several conflicting pairs.

| Stream | Frames | Free pairs | Frames below the threshold | More than 2e−9 nm inside |
|---|---:|---:|---:|---:|
| Original C++ | 4,160 | 18,112 | 36 | 34 |
| Rust direct | 4,160 | 17,666 | 0 | 0 |
| Rust from C++ cut | 918 | 6,124 | 0 | 0 |

## Why the programs diverge

At all 15 first differences the [conflicting free pairs](branches.tsv)
include a bulk endpoint that was previously bound. There are 16 such
pairs, including two in R-dense seed 123. In A-dense seed 1, both
endpoints of the conflict were previously bound. Two simultaneous
breaks expose a pre-existing separation of 0.489977 nm. Rust keeps
the two affected bonds and commits a separate break.

* At 13 starts, reverting the free motion still exposes a conflicting
  pair. Rust restores the affected bonds. In A-triple seed 17 the
  previous distance was 0.845909 nm, the C++ distance after release was
  0.430547 nm and the required free distance is 2 nm.
* In A-chain seed 832 and R-chain seed 17, the prior positions admit
  the release. Rust reverts the conflicting free motion and leaves the
  bond broken. The first difference is in coordinates. R-chain seed 17
  has no count difference through step 64.

All 15 random states agree at the first branching step. Each
[paired input](cuts.zip) includes the native snapshot, the last
C++ checkpoint before divergence and its generator, plus the next
two original frames. Native recovery reproduces the full snapshot
after each step. C++ import reproduces Rust bond IDs and random state
on all 918 sampled instants including the 15 cut frames. The largest
center difference in the [45 cut-adjacent frames](seams.tsv) is
1.000000082740371e−9 nm. Keep this precision result separate from
the printed-coordinate test.

See [the first differences](first.tsv), [summary](summary.tsv),
[receipts](receipts.tsv) and [reproduction](../../TESTING.md#mixed-fiber-release-seams).
