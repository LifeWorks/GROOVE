# GUI reactions through serial and deterministic MPI restart

The runner used solver and GUI `cf7da14c8eda80d88ddab3d74c0bd76261484077`.
The reference was the unmodified executable from 316507.bcm11. The
[previous whole-suite run](../9cv/README.md) remains the point-model
scaling and package reference. See [reproduction](../../TESTING.md#gui-reaction-controls).

## Controls

| PBS job | Queue | Result |
| --- | --- | --- |
| 317084 | craven | [Old GUI](baseline.tsv) on 13921dc, driver 1e7096e. 28 discrepancies in 47 form checks. All seven exported models failed to load. |
| 317087 | capybara | [50 form checks](forms.tsv) and [17 accepted inputs](models.tsv). [Counts, trajectories, native splits, matrices and final coordinates](compare.tsv) and [187 frame comparisons](frames.tsv) passed. |
| 317088 | craven | 481 functional tests, including the [point GUI fixtures](../../tests/gui_pairs.rs). |
| 317089 | capybara | The 69 physical controls reproduce the [existing list](../9cs/passed.txt). Some overlap with the functional run. |
| 317090 | capybara | 18 state-observable cases on point and rigid templates across three layouts and three modes. |
| 317094 | capybara | Driver afbc27c. [83 MPI segments](parallel.tsv), 1,162 matching files. |

Runs 317066 and 317092 stopped on a directory name collision before
completing their comparisons. Both drivers now prefix model folders with
`model-`. The 317083 and 317085 probes are diagnostic runs.

## What the traces show

The [widget driver](../../pbs/gui_reactions.py) uses Tk callbacks on a
virtual display. It records reaction arrows and labels, independent
orientation angles, state menus scoped by molecule, rejected form input
and integer apportionment of state fractions. [#119](https://github.com/LifeWorks/GROOVE/issues/119)
through [#124](https://github.com/LifeWorks/GROOVE/issues/124) cover these
GUI fixes. The solver accepts the exported files as written, including
the default contacts, isotropic rotation and transition settings
([#125](https://github.com/LifeWorks/GROOVE/issues/125)). The labels name
declarations separately from observables and release references
([#127](https://github.com/LifeWorks/GROOVE/issues/127)).

[Time series](events.tsv) distinguish actual events from parsing checks.
With one A and one B initially at contact, seed 1 gives a dimer in step
one. The release control separates again in step two. Two identical
points form one dimer in step one. With seed 207 the standalone parent
case creates 13 B points while all 12 A points remain
([#128](https://github.com/LifeWorks/GROOVE/issues/128)). The mixed
`child` control has no births in this short run. In `coupled` the free
state switches occur without a contact event. The independent state
control ends with six particles in each state.

Each case runs through step 10, then splits at 4 and resumes from the
native checkpoint. The two final checkpoint files and final coordinates
match exactly. The C++ run repeats its last observation (#8). Counts,
transition matrices and 15 of 17 trajectories are identical through the
first copy. For both sink variants the C++ header declares two extra
rows at steps 5 and 8 (#7) and the coordinate order changes at step 8.
Each frame has the same multiset of labeled rows. The check preserves
multiplicities. Every Rust frame has the correct count. The final
coordinates match byte for byte in all 17 cases. Each native trajectory
also goes through `nerdss-data xyz-pdb` at step 10.

[The MPI driver](../../pbs/gui_parallel.pbs) compares full output
directories against 317087. Each case runs at four ranks, then uses four
ranks for the prefix and two ranks with two Rayon threads each for the
suffix. Nine cases use local contacts. Eight use local motion and both
resident modes. The parent case communicates the selected center from
its unique owner before sampling placement. This exercise uses the
deterministic MPI engine. The independent-stream domain solver retains
its narrower model contract.

## Remaining work

The GUI exports both directions of the contact-triggered state change.
Their first-step count mismatch in the C++ reference is tracked under
[#126](https://github.com/LifeWorks/GROOVE/issues/126). Those controls
are outside this 17-case set. Point transition histories and independent
parent creation use native restart in this revision. Retain the original
C++ outputs and check species conservation independently when extending
the contact rules.
