# Two spectator states on a compartment crossing

Each group has 32 trajectories covering entry and exit, default and
alternate initial states, two distances and four seeds. Eight entries
and two exits succeed, six on step 1 and four on step 2. The other 22
keep the original state. A transfer starts the destination in U and B.
With a destination switch the next step changes U to P. The two final
tables share a digest because they record the arrival state and first
difference. [check.py](check.py) also reads the subsequent states in
the raw time series, where the groups differ.

| PBS | revision | reference | counts | C++ to Rust at 3 |
|---|---|---|---:|---:|
| [317434](before.tsv) | cfef33e | 316507 | 27/32 | 0/32 |
| [317437](intermediate.tsv) | 39dda4b | 316507 | 32/32 | 22/32 |
| [317444](states.tsv) | 78d3d0e | 316507 | 32/32 | 32/32 |
| [317447](states.tsv) | 0c91d71 | diagnostic | 32/32 | 32/32 |
| [317448](switch_before.tsv) | 0c91d71 | diagnostic with switch | 32/32 | 0/32 |
| [317449](switch.tsv) | e09441a | diagnostic with switch | 32/32 | 32/32 |
| [317450](states.tsv) | e09441a | 316507 | 32/32 | 32/32 |

The native continuation and return to C++ pass every row. All fresh
coordinates and random states match in these comparisons. 317432 used
a different exclusion rate and incorrectly formatted coordinates. No
row from it is counted.

- [#165](https://github.com/LifeWorks/GROOVE/issues/165) affected the
  five crossings starting from P and A. Reset the destination state indices.
- [#166](https://github.com/LifeWorks/GROOVE/issues/166) used the wrong
  absolute species in the binary transmission record. Each site needs
  the sum of the widths of all preceding sites. Keep unqualified states
  blank in the rule.
- [#167](https://github.com/LifeWorks/GROOVE/issues/167) leaves blank
  spectator identifiers on a transferred C++ molecule. Accept a default
  state only with the correct index, species and a possible prior transfer
  to the other side. Rust writes explicit state names. The PBS diagnostic
  changes only how a copy of the C++ initializer handles unspecified
  states. It preserves names for a subsequent state change.
- [#168](https://github.com/LifeWorks/GROOVE/issues/168) requires both
  transmission directions in the absolute ID of the next switch.
  The relative ID remains 7. The absolute ID changes from 14 to 16.

317438–439 and 317445–446 passed 635 serial and 546 functional checks.
317451–452 passed 636 and 547. These suites overlap. 317440–443 reproduce
[post-crossing binding](../9bq/README.md), [concurrent groups](../9cc/README.md),
[competition](../9bv/README.md) and [exterior bonds](../9bn/README.md).
The three #87 wall differences remain. 317462 at f033a02 verified the
earlier controls and the raw results of 317449–450 including 64 trajectories,
192 continuations, step-3 labels and later switches.
See [replay commands](../../TESTING.md#compartment-state-transfer).
