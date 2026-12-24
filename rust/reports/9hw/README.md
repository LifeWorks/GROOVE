# Point order after removal

[Issue #252](https://github.com/LifeWorks/GROOVE/issues/252) was
reproduced when removing S left a single F followed by a single E.
Solver `a15a59b3dd181f906ee0c2d16643a121a82d4ba9` retains stable
particle IDs, visits the vacated slot's replacement at its new rank
and preserves the previous slot order for scheduled XYZ. Final XYZ and
serial restart use the compacted order. This path requires
`--serial-neighbors`, point pairs and removals without births.

Driver `0307359e4a965dbc5ac06a843b1879a8062bba4c` uses the
[original 192 cases](../9hu/terminal.tsv) and retains their availability.
[Job 330325](shared_points.tsv) used box reference 316507 and sphere
reference 311745. E and F have opposite endpoint order. Each of the
two actions has three declaration orders, four rate choices and four
starting conditions in two geometries. A dot denotes free S, E and F
denote the bound partner and X denotes a switched or removed S.

| [Decision](gates.tsv) | Passed | Total |
|---|---:|---:|
| Strict, including stale headers, terminal order and absent references | 120 | 192 |
| All available physical trajectories and three continuation paths | 156 | 156 |
| Step 2 native split against the continuous Rust checkpoint | 192 | 192 |
| Step 2 Rust export and import against the native suffix | 192 | 192 |

The available comparison requires labels, counts, printed coordinates
at each scheduled frame, ten random states and all five observable
checks. It also requires a native split, C++ import and return to C++
at step 1 or 3. At step 2, 54 cases use v47 and 138 use v38. The extra
round trip checks XYZ, final coordinates, counts, observables and RNG.
The 36 stale headers include three cases with a reordered last duplicate.
The 36 missing sphere references remain [#253](https://github.com/LifeWorks/GROOVE/issues/253).
The successful process exit reports completion of the available and Rust
checks. The strict gate still fails.

330323 and 330324 expected the encounter to be the last checkpoint line.
The updated test at `bd117a5` checks the stable endpoints and both
appended ranks separately, then resumes from v47, RX1 and untagged
single-copy records. See the [receipts](receipts.tsv),
[queue](queue.tsv), [queue decisions](scheduling/decisions.tsv)
and [reproduction steps](../../TESTING.md#shared-point-actions).
