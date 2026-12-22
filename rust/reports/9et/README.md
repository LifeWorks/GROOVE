# Surface release changes and reader controls

The [timeline driver](../../pbs/surface_timeline.py) runs 64 histories,
crossing two geometries, two populations, four schedules and four seeds
from [9er](../9er/README.md). It replaces the on and off rates for all four
types on steps 1, 4 and 7. For three schedules the phases rotate through
rapid, mixed and held release. The fourth starts held, parks both rates
at zero, releases without capture, then reopens capture. All rates on
the soluble reactions stay zero.

The independent [reconstruction](measure.py) checks the actual input
edits, replays each BOND and BREAK by rod ID and compares the resulting
occupancy with all four type counts. The first step captures 532 rods.
The 192 subsequent segments have 1,299 captures, 1,524 releases and
1,213 repeat captures. All 133 parked sites in the 16 pause and release
runs release on step 5. No event occurs while both rates are zero.

At each edit the native reload reaches the same final native bytes.
Serial reads of the marked file from before and after the edit reproduce
the same counts, actions, MT words and recorded poses. There are 161
v41 and 31 v42 edits. The checked-in
[test case](../../tests/surface_add.rs) reads the original C++ step 4 of
box-1-drain-123 with `--cpp-stage 1`. It verifies all four releases and
the subsequent recaptures.

## C++ readers

The first two jobs use `59797b6aa19b29cb0821c981e3c3beb31d7810d8`.
The other two use `b29cbd0e61222a3b2383796bac855ef908d2f827`.
Each control starts with the same 316507 archive. Only job-local copies
of the serial source change. The Rust solver is identical in all four.

| PBS job | C++ behavior | Exact histories | Unmarked imports compared |
|---|---|---:|---:|
| [317716](original.tsv) | Original | 46/64 | 176 |
| [317717](release.tsv) | [Release at zero capture](../../pbs/surface_reference.py) | 62/64 | 192 |
| [317722](center.tsv) | [Keep the loaded center](../../pbs/center_reference.py) | 48/64 | 176 |
| [317723](both.tsv) | Both changes | 64/64 | 192 |

A history must reproduce the counts, printed coordinates and MT at every
step in both directions. The first three jobs exit 1 on the documented
differences. If the previous return has different counts or MT, the next
unmarked input is unavailable for this comparison. The missing comparison
also fails the history. A coordinate-only difference leaves the next
import test enabled. All columns including the maximum full-precision
distances in nm are retained in the tables.

* [#179](https://github.com/LifeWorks/GROOVE/issues/179) accounts for 16
  returns on step 5 with the sites still occupied. The next 16 unmarked
  imports are skipped. The original C++ output contains no releases for
  these segments.
* [#194](https://github.com/LifeWorks/GROOVE/issues/194) accounts for both
  remaining histories. The original reader recomputes the component
  center after loading it. Keeping the saved center for a singly attached
  spherical rod removes the differences. For sphere-1-rapid-61 the
  returned step 7 and the next import differ on the printed frame.
  For sphere-4-rapid-17 the step 7 discrepancy is only 3.68e-14 nm
  but step 9 of the subsequent import differs in print. Twelve otherwise
  comparable returns and seven imports have a nonzero molecular distance.
  The largest is below 5.87e-6 nm.
* In [317721](cycles.tsv) the center change alone also resolves the
  fixed-rate #194 case from 9es. All 48 histories, 144 C++ self restarts
  and 144 returns match at full recorded precision. [#191](https://github.com/LifeWorks/GROOVE/issues/191)
  remains an event output exception. All available C++ releases are checked.

317701, 317709 and 317710 were the initial pilot and strict runs. The
earlier driver stopped at the first unmarked discrepancy. 317715 and
317718 used the old Makefile from before [#136](https://github.com/LifeWorks/GROOVE/issues/136).
The binary digest proved these repeated the original behavior. The new
driver requires a relink of the entry point and a different executable
digest. 317714 did relink because it also changed the release routine.
Its output matches 317723. 317726 independently reconstructed all five
tables and the extra controls.

See the [reproduction commands](../../TESTING.md#three-surface-rate-changes).

317727 on `b102886717465bdb773e56ee932914517f4fe350` repeated the
raw checks for 9er, 9es and 9et, including the archived restart fixture.
317728 and 317729 passed 678 serial checks and 587 functional tests on
the same revision. The test sets overlap.
