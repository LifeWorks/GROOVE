# Contact state changes in a box and a sphere

All passing controls use `40a29b645f46f34ff28bdeda9ca5f2e74eb05be2`.
See the [commands](../../TESTING.md#contact-state-controls), [inputs](../../tests/fixtures/gui/state)
and [independent record checks](check.py). These are two soluble points,
one centered site apiece, ten steps, with one-way or reversible state
changes that leave both participants free. Rotation and zero rotation
are separate association controls. This test does not establish behavior
on a membrane, in a many-body conflict or with distributed decisions.

## Direct results

| Job | Queue | Evidence |
| --- | --- | --- |
| 317103 | capybara | [144 rows](contact.tsv), each with a native split after step 4. The final checkpoint and coordinates match the uninterrupted run. |
| 317104 and 317108 | craven and capybara | [GUI controls](../9cw/README.md) reproduced, including the same 50 form checks, 17 models and 83 MPI segments. |
| 317105 | capybara | 484 functional tests passed. |
| 317106 and 317107 | craven | 69 physical controls match the [prior list](../9cs/passed.txt) and 18 layout and mode runs passed. Some tests overlap. |
| 317109 | capybara | [432 segments](parallel.tsv). All 6,048 files matched the corresponding serial directories. Each case uses four ranks for a full run and for the first four steps with local contacts. Two ranks with two threads each resume the second part. |

Each volume has ten state variants with seeds 1 through 4, then two
association controls with seeds 1 through 16. Of 80 state runs, 48 change
state at least once, five more than once. There are 23 changes in the box
and 31 in the sphere. The other 64 runs distinguish the six normal draws
for a rotating point retry from the three draws at zero rotation
([#129](https://github.com/LifeWorks/GROOVE/issues/129)).

## How to read the reference columns

The [PBS driver](../../pbs/contact_states.pbs) retains the original
316507 box executable and the existing 311745 soluble-sphere reference.
317096 could not finish the sphere comparison with the former.
Corrections apply only to disposable job copies. In each row,
`control=same` verifies identical trajectories, transition tables,
checkpoints and final coordinates before and after the count correction.
The following effects overlap across columns.

* [#126](https://github.com/LifeWorks/GROOVE/issues/126) changes the count
  lookup from local state to global species. The count time series changes
  in 28 rows.
* [#130](https://github.com/LifeWorks/GROOVE/issues/130) affects the first
  reverse channel. Replacing that reversible rule with its explicit
  one-way directions changes counts or coordinates in 22 rows.
* [#131](https://github.com/LifeWorks/GROOVE/issues/131) affects the
  direction of soluble displacement. Reversing the translation signs in
  the sphere copy changes 14 rows. One row changes in both the explicit
  direction and the displacement comparisons.

The six output comparisons use the **last applicable control** for each
case, allowing only the reference's exact duplicated last record or frame
([#8](https://github.com/LifeWorks/GROOVE/issues/8)). A passing comparison
can therefore include a difference from the original executable.

## Diagnostics retained

The [first probe](317097.tsv) on cf7da14 rejected 56 state models and
diverged on seven rotating association runs. It exited successfully in
probe mode. The [next run](317098.tsv) on f56b6ad passed 107 of 120.
Ten disagreements involved repeated state changes, three involved sphere
displacement. Preserving the source encounter kernel through a change
([#132](https://github.com/LifeWorks/GROOVE/issues/132)) gave
[129 of 136](317102.tsv) on 14f62fe. Both intermediate strict runs exited
with code 1. The final run applies the direction and sphere corrections
together where needed, restores the original mass center when diffusivities
differ ([#133](https://github.com/LifeWorks/GROOVE/issues/133)) and adds
eight 1 to 3 mass-ratio controls.
