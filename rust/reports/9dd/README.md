# Signed population observations

On 2026-12-21, solver b965421 passed the serial build and test job
317201 (590 tests) and the release functional job 317204 (501,
overlapping). [Reproduce the checks](../../TESTING.md#independent-population-observations).

- 317199 used b597253 and the unmodified serial executable from 317146.
  [44 inputs](reference.tsv) cover a source, a sink, a parent creating
  a child and four mixed models with shared and separate labels at
  seeds 1, 3, 123 and 207. The [392 observations](samples.tsv)
  include 25 negative removal values, down to −38. For separate labels
  the live count equals made + lost − initial. Both start at the
  original type's copy count. A shared label starts there once.
- 317206 used driver ddd37e2. [Fresh runs](population.tsv) agree on
  both tables, final XYZ and all 392 random states. A native split at
  step 4 yields the same final state. Across the two saved checkpoints
  per input, 49 use v36 and 39 also carry a removal permutation in v37.
- The [132 splits](exchange.tsv) at 1, 4 and the penultimate step test
  Rust reloading its own serial export, Rust continuing a C++ checkpoint
  and the C++ peer continuing Rust output. Counts, labels and the
  final random state match in all paths. Rust reloading its own files
  matches the native result exactly. With original C++ parents, 39
  native results match exactly, 29 differ in IDs, 38 in IDs and the
  global slot permutation, 20 in coordinates and 6 in both coordinates
  and IDs. The largest absolute coordinate difference is 7.11e-15
  rounded up. Per-type removal order agrees. Original parents lack
  [RX1 and RO1](../9cy/README.md).
- 317203 with bdf308a failed [only the returned count comparison](before.tsv).
  [#142](https://github.com/LifeWorks/GROOVE/issues/142) corrected the
  comparison to include the header and restart sample that the C++
  count writer retains. The observation writer starts after the split.
  The checker requires all other fields to agree with the rerun.
- 317207 compares [308 deterministic MPI segments](parallel.tsv).
  Each input runs at four ranks, then splits at 4 with local motion,
  spatial residence and block residence. Each resumes with two ranks
  and two threads. All 5,516 files match serial. 317208 checked the
  committed tables against the original job directories on 28f4b68.

These runs exercise independent creation and removal. Dynamic point
reactions and changes to a parent's state need their own controls.
