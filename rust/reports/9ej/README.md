# Replacing rigid-body rates at a restart

Revision `4f6a4162b1f80b361072a3ec4498fa33a5c5ccaf` covers fixed
soluble assemblies in a reflecting box or sphere. Two ordered rate files
follow iteration 1. Each edit recompiles the complete reactions and
retains geometry, current links, transition clocks and the random stream.
The original encounter probability belongs to the rate and occupancy at
the beginning of the preceding step.

| PBS | Inputs | Cases | Mid-edit or immediate v39 saves | Native splits | Serial continuations |
|---|---|---:|---:|---:|---:|
| 317521 | [Two, four and seven sites](rigid_rates.tsv) | 96 | 96 | 192 | 480 |
| 317520 | [Competing joins](conditional_edits.tsv) | 100 | 190 | 200 | 500 |

Both tables compare the first step with a fresh C++ run. Box cases
use 316507 and spheres use 311745. The native reference applies both
files directly. One split inserts a save between edits. The other saves
immediately after both edits and again at step 4. Both agree byte for
byte with the final native checkpoint at step 10.

The five serial comparisons import the C++ parent and two Rust-written
serial cuts at step 1, then start independent C++ continuations from
the fully edited Rust exports at steps 1 and 4. Compare column labels,
all count rows, XYZ frames, final coordinates and each subsequent MT
state. C++ omits the restart frame from its trajectory and repeats the
last sample. Check the duplicate before removing it. The first 4,996
bytes cover the MT state and cursor. The references execute the
edited rules from the serial files. They do not parse Rust rate files.

## Discriminating examples

* Fifteen initially bound pairs remain bound through the stop and
  dissociate with the new reverse rate on step 2. Six traces alternate
  binding and release. The other pair controls include switching to
  macroscopic rates and reopening a disabled channel.
* [#173](https://github.com/LifeWorks/GROOVE/issues/173) reproduced
  an invalid mobility error on a conditional join. A+B formed while A+C
  and C+B were still free. Retire the old free channel when its rate
  becomes zero, even when an occupied alternative remains active.
  With seed 123, retuning a surviving contact keeps one bond. Removing
  both old contacts or stopping and reopening A+C gives two bonds at
  step 2 and three at step 3 across all ten geometry and width settings.
  Seed 17 provides the controls without a first-step join.
* [#174](https://github.com/LifeWorks/GROOVE/issues/174) covered a stop
  and a return to the identical initial rate table. The unmarked
  C++ parent had given one bond instead of two on step 2. All 20
  repeated-table cases now report the ambiguity without a hint and
  agree with native continuation using `--cpp-stage 0`. The BR1 record
  on both edited exports permits immediate import without the hint.
  An independent C++ pass drops BR1 when it writes a new file.

## Controls and replay

317504–509 on 372df84 covered 645 serial and 556 functional checks and
four existing tables. 317510 on 06c6b54 and 317512 on 3d13cb1 agree in
all 96 cases. 317511 tried to retune just one of two overlapping occupied
alternatives and correctly stopped at the ambiguous input. 317517 on
f951089 updated both rows and passed 80 cases. 317513–516 passed 646
serial and 557 functional checks and reproduced the two 9ei tables.
The final tables retain all earlier outcomes and native digests and add
another serial read plus the repeated-table cases. 317524–525 reproduce
both 9eg tables. Test totals overlap across suites.

Use [the PBS commands](../../TESTING.md#rigid-body-rate-changes) to
repeat the runs. Run `python3 -B rust/reports/9ej/check.py` for the
tracked evidence. The archive job additionally checks the original
reference binaries, BR1 sources, native files, frames and random streams.

At 4f6a416, 317522 passed 647 serial checks and 317523 passed 558
functional checks. 317526 used the release build with `run.pbs`,
`CPP_STAGE=0` and the two paths in `ADD_LIST`. It produced one bond
at the cut and two at the next step in the box control with seed 123.
