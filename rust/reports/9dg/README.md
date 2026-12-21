# Independent state changes with population labels

At `1af6463b38e5254da6e6d7bf74c05ccf2e9c04ea` the native v36 and
v37 files carry cumulative changes even after every contributing point
is removed. See [commands](../../TESTING.md#mixed-independent-labels).
PBS 317235 passed 599 serial workflow tests. PBS 317237 passed 510
release functional tests, with overlap between the suites.

## Controls

The [128 original runs](original_reference.tsv) and [128 diagnostic
runs](reference.tsv) use the same inputs and seeds. In each case 12
points of type B start in state U and can switch to P. The eight edits
are a source, a sink, both, parent-dependent creation of A, and separate
births or removals in either state of B. Four naming schemes cover just
the change, separate counters, a shared label declared by the change,
and the same name declared by an edit first.

[The checker](check.py) reconstructs cumulative changes from P except
when P is itself born or removed. In those cases changes equal 12 minus
the remaining U count. Independent creation and removal terms follow
the change in the affected population. A shared label starts at zero
when the change is first. With the edit first it starts at the initial
type count, 5 for A or 12 for B. Both counters for the source plus sink
case satisfy a joint count identity while moving in opposite directions.

The [original samples](original_samples.tsv) from job 317233 and
[diagnostic samples](samples.tsv) from 317234 differ in 424 of 1,280
observations across 48 cases. These are 152 samples with creation of P
([#105](https://github.com/LifeWorks/GROOVE/issues/105)), and 112 and
160 samples with removal of U and P
([#106](https://github.com/LifeWorks/GROOVE/issues/106)). The second
build uses the same two corrections as PBS 316705. No change was made
to the unmodified reference.

## Independent and parallel checks

Job 317236 matched all 128 diagnostic and 80 unmodified controls for
[labels, counts, final XYZ and streams](population.tsv). Splitting at
step four retained exact native snapshots. The [896 MPI segments](parallel.tsv)
of 317238 compare full MPI runs and three split paths, local motion,
resident motion and block updates. Each split went from four ranks to
two ranks with two threads each. All 18,560 files matched the serial
counterparts byte for byte.

Job 317250 exposed [#146](https://github.com/LifeWorks/GROOVE/issues/146).
The checker initially expected the same row order before and after slot
compaction. Job 317251 verified all raw files at `89e757a`. Across the
1,408 diagnostic trajectory frames, 1,176 had identical order. The
other 232 had the exact same whole particles and multiplicities on
removal steps. This included 60 sink-only, 60 combined, 64 U removal
and 48 P removal frames. The C++ files had 280 stale lengths and 128
repeated terminal samples, four of which changed order. Native segments
were checked in the original order, including their common endpoint.
