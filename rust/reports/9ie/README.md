# Six serial declaration orders with two switches and a removal

The [driver](../../pbs/joint_actions.py) tests A and C independently
with a common partner R. D denotes removal of a fourth type B. A and C
in the order column are free-state declarations, a and c their
reversible bindings. Each order is tested with all particles free,
with A and R initially near contact, and with C and R near contact.
Seeds 1 and 832 split at step 1, seeds 17 and 123 at step 3.

| Run | First-step imports | Step 3 imports | C++ returns | Scheduled coordinates | Strict XYZ headers |
|---|---:|---:|---:|---:|---:|
| [330385, 6c51b75](original.tsv) | 0/36 | 36/36 | 72/72 | 72/72 | 0/72 |
| [330387, 0607f3d](repaired.tsv) | 36/36 | 36/36 | 72/72 | 72/72 | 0/72 |

Both comparisons correctly exit 1. Every row retains the step-1 header
discrepancy [#7](https://github.com/LifeWorks/GROOVE/issues/7).
The particle records, state counts, observations, final coordinates and RNG
samples match. All native splits and Rust serial reimports pass. The
[checker](check.py) verifies that only the two import fields changed on
the 36 rows in question. See the [summary](summary.tsv).

[#261](https://github.com/LifeWorks/GROOVE/issues/261) concerns a
different part of the reference. The [stock file](../../tests/fixtures/point_types/removed/README.md)
at step one records C at 0, but R still names its previous partner
as 3. In an untagged file, the reader can reconstruct this one move at
the first step from the original single-copy types when there is no
birth or addition and the complete survivor order matches the move.
It then checks the restored encounter against its rule. Keep RX1 for
ambiguous histories.

330383 and 330384 reached a final-step error in the new test
([#260](https://github.com/LifeWorks/GROOVE/issues/260)).
330388 and 330389 then reached the exact cross-language coordinate
assertion ([#262](https://github.com/LifeWorks/GROOVE/issues/262)).
R.x at step one is 6.641364330475345 nm in C++ and 6.641364330475344
in Rust. The test now verifies the exact saved value on import, checks
each coordinate against fresh motion within 1e-13 nm, and requires
exact particle IDs, states and final native snapshot. Commit
`e61ad45db0dd3d621b19380eaa880c348b83769d` changes the test only.
330391 passed 751 serial checks and 330392 passed 648 functional
checks with overlap. See the [reproduction commands](../../TESTING.md#point-deletion-with-state-changes),
[queue choices](scheduling/decisions.tsv), [jobs](queue.tsv) and
[receipts](receipts.tsv).
