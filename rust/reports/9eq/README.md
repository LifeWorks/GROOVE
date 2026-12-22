# Dense clusters on a spherical implicit surface

The rod solver at `7a842c72387b28d7bb1b0376a5a1e3078350b622` admits
`clusterOverlapCheck` for two or more types of equal two-site rods on a
shared implicit surface. The restart must use the same flag. The tests
compare the physical chord policy with the opt-in serial neighbor search.
All 75 initial configurations use a radius of 70 nm, 3,800 available
sites and ten steps of 0.1 µs. A and B can each attach. Their soluble
on rate is zero, so the free tips must stay at least 1 nm apart. There
are no forced contacts or reductions to the 100-attempt retry limit.

## Results

| Job and result table | Cases | Exact counts | Exact MT streams | Exact printed XYZ |
|---|---:|---:|---:|---:|
| 317635 [rings](rings.tsv) | 51 | 31 | 31 | 1 |
| 317636 [rings with partner reflection](rings-reflected.tsv) | 51 | 31 | 31 | 21 |
| 317633 [29–32 neighbors](threshold.tsv) | 24 | 24 | 23 | 0 |
| 317634 [29–32 with partner reflection](threshold-reflected.tsv) | 24 | 24 | 24 | 15 |

The standard executable is the 316507 reference. The diagnostic rebuild
adds [wall reflection](../../pbs/cluster_reference.py) for every mobile
attached group at each substep. The driver normally reflects only the
initiator after the sweep. All four jobs exit 1 at the strict equality
assertion. Each table lists the first differing step per quantity.
A dash means no difference over all ten steps. The first five fields
identify a case. The next two groups of five show peak occupancy,
maximum threshold count, maximum substep count, maximum retries and
number of fallbacks for Rust serial and native motion. Then come
the C++ fallback count and the three comparisons.

[Full precision coordinates](geometry.tsv) explain the differences.

* In 19 rings the original first frame has free tips inside sigma after
  two simultaneous captures ([#32](https://github.com/LifeWorks/GROOVE/issues/32)).
  At the equator with 15 neighbors, 1.8 nm and seed 23 the first frame
  is valid. The next pair sweep reports failure and finishes at
  0.1839072434 nm ([#187](https://github.com/LifeWorks/GROOVE/issues/187)).
  Rust rejects the conflicting step and retains the previous valid
  positions. These 20 cases remain outside the agreed trajectories.
* The original partner radius exceeds 70 nm in 74 cases, up to
  70.000242138 nm ([#185](https://github.com/LifeWorks/GROOVE/issues/185)).
  This changes the random stream at step 8 in the equatorial
  31-neighbor, seed 123 threshold run. The wall correction removes this
  difference. Both Rust modes kept all 750 frames within 70 nm up to
  3e-14 nm roundoff and preserved both 0.1 nm arms. Their minimum
  separations were 1.00322053 and 1.00039314 nm respectively.
* For all 55 cases with valid free-tip distances the reflected reference
  has identical counts, MT and fallback totals. The maximum Cartesian
  component difference is below 7.4e-8 nm. In 34 of these cases the
  serial comparison naturally falls back to individual pair checks,
  284 times in total. Three of the same cases also trigger six native
  fallbacks. The populations and retry counts are measured independently.

## Changes and provenance

1. 317615 and 317616 on 3f47390 ran the [initial 20](initial.tsv).
   317618 on 6161963 scanned [210 Rust controls](pilot.tsv). The pilots
   skipped C++, so the last four columns there do not measure agreement.
   317619 on 3193103 stopped individual exchanges at the first printed
   mismatch. 317620 on 5549b21 recorded all [51 cases](directed.tsv).
2. 317621 on a4fd390 kept directed draw order and counted each tip
   pair [once](unique.tsv). In the 16-neighbor case with seed 61 this
   changed the threshold count from 32 to 16 and restored the step 3
   cursor of 213 ([#186](https://github.com/LifeWorks/GROOVE/issues/186)).
   317622 on 2d79cd4 [restored rotation draws](rotations.tsv) on
   soluble retries ([#188](https://github.com/LifeWorks/GROOVE/issues/188)).
   With 20 neighbors, seed 99 the step 2 cursor changed from 457 to 215.
3. 317623 on 751d8ad used [depleted density](depleted.tsv) after
   each capture. 317624 and 317625 on 9bd10a0 [match the serial search
   density](chord.tsv) while enforcing physical capacity at selection
   ([#189](https://github.com/LifeWorks/GROOVE/issues/189)). All three
   first-step differences at seed 61 disappeared. 317626 and 317627
   on 6836952 isolated the wall correction. A residual step 6 MT
   difference near the pole remained in 317626.
4. 7a842c7 uses the mean-radius arc for a serial encounter between
   two attached groups ([#190](https://github.com/LifeWorks/GROOVE/issues/190)).
   The step 5 chord is 6.26569 nm, the cutoff 6.26631 and the arc
   6.2678. The step 6 cursor is now 624. Serial cluster retries still
   use the xy projection and fallback checks the chord. The default
   uses physical distances. A virtual surface visit can contribute
   to the serial threshold. The polar fixtures with seed 23 have
   exactly 30 and 31 distinct contacts on the first mobile step.

## Verification

317647 built the [measurements](geometry.tsv) and 317658 and 317659 independently
rechecked them. For each reference the 75 cases cover 300 native splits
and 300 imports of Rust serial exports at steps 1 and 3. The 56 valid
first frames per reference add 56 imports of original files and 56
returns to C++. Counts and streams after import matched Rust in all
56 cases. Returns reproduce the original count and stream comparisons.
The 75 uninstrumented runs 317645 and 317646 at
`3888297bcbeb0abdd7ff74af729a210ee648e602` have identical published
trajectories, counts, MT and final native snapshots. 317628 and 317629
on 8e01eff passed 672 serial and 583 functional checks. 317630–632
reproduced the earlier cluster and surface controls. 317637 and 317638
on 3888297 passed 674 serial and 584 functional checks. The two suites
overlap. See [commands](../../TESTING.md#spherical-rod-clusters).

The [seven regression tables](regression.tsv) include 317639 and
317641–644 matching 9bm, 9el, 9em, 9en and 9ep byte for byte. 317640
still exits 1 with the 27/32 exact XYZ comparisons from 9eo. The
[contact table](contact-arcs.tsv) has identical outcomes, including
the previous rounding and geometry exceptions. Four spherical cases
now store arc distances and corresponding weights in both rate branches.
The check compares the other snapshot fields against 317599.
