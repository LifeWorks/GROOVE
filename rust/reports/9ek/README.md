# Interleaved rate changes and new competitors

PBS 317549 on `1bdcbc7c7fadabda0d0f1c6e7240c03bac8c39f4` passed
the [48-case grid](sequence.tsv). Two seeds, two geometries, three
template layouts, one or twelve copies and two rate schedules exercise
five changes after the first step of a competing join.

1. Change or stop the free A+C encounter.
2. Append four-site D with an activating switch.
3. Set the A+D rates, including a rapid release.
4. Append seven-site E with a stochastic switch.
5. Stop free C+B or restore the initial A+C rate.

Each case compares a direct application of all five files with a native
cut after every prefix. All 240 intermediate files use v39. A separate
schedule allows D to switch and move for two steps before the last three
changes. It has a split at step 6. Both schedules end at step 10.
The 288 native splits reproduce their respective final checkpoints
byte for byte. The 336 serial imports include the original C++ parent,
each of the five immediate prefixes and the delayed two-file prefix.
All 96 C++ returns agree on count labels and values, XYZ frames,
final coordinates and MT states. D becomes active at the first update
after its addition. E shows 300 final activations across the immediate
schedules and 270 across the later ones.

## Three independent fixes

| Revision | PBS | Immediate returns | Delayed returns | Evidence |
|---|---|---:|---:|---|
| 7ef8b2e | 317528 | Stopped at case 5 | Partial | [#175](https://github.com/LifeWorks/GROOVE/issues/175) |
| 25736ae | 317531 | Stopped at case 7 | Partial | [#176](https://github.com/LifeWorks/GROOVE/issues/176) |
| 04100b2 | 317540 | 39/48 | 48/48 | [Complete failing grid](before.tsv) |
| 5fe10ab | 317541 | 45/48 | 48/48 | [Box correction](wall.tsv) |
| 1bdcbc7 | 317549 | 48/48 | 48/48 | [Sphere correction](sequence.tsv) |

* In the box at seed 123, A releases D on step 6. B remains bound to A
  and can bind C, completing a ring at the next update. The old code
  applied the group's motion restriction to B's reaction as well.
* At seed 17 the new A+D pose needs a joint reflection at the upper
  wall. The six box cases now retain the step-3 bond and its geometry.
* [#177](https://github.com/LifeWorks/GROOVE/issues/177) affected three
  sphere cases at seed 123. On step 9 the proposed A site comes within
  0.698791 nm of D in slot 4. Both C++ attempts reject the proposal.
  All fixed soluble assemblies now apply the external-site test,
  including a two-site parent after a wider species joins the model.
  Rust rejects both visits and accepts the new pose at step 10.

Earlier passing cases keep their final checkpoint digests, including
all delayed continuations. The serial and functional checks, with
overlapping coverage, passed 648/559, 649/560, 650/561 and 651/562
checks in successive pairs of jobs 317529–530, 317532–533, 317542–543
and 317550–551. 317534–538, 317544–545 and 317552–556 reproduced earlier
rate, join, addition and state controls. PBS 317557 used 890d8f2 to
recheck the raw data including all three first divergent frames.

See the [replay instructions](../../TESTING.md#interleaved-rigid-body-changes).
