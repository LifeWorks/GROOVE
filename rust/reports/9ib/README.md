# Fixed populations with planar state changes

[330360](mixed.tsv) and [330361](flat.tsv) tested solver
`66569f06a15614d47261d28f0eeb6bbee1ec0abe` against the serial C++
reference from 316507. A changes from U to P at release or on a free
step. A alone, R alone or both points lie on the lower face. For each
geometry the 16 cases cover two declaration orders, two seeds and four
rate combinations. The terms `switch`, `free`, `release` and `both`
select catalytic conversion, conversion while free, plain release and
competition respectively. Dots denote a free U site, B a bond and P
the final state.

All 48 trajectories agree for 11 scheduled frames, copy counts, event
observables, final XYZ and the serial RNG samples. Each trajectory
also passed the native split and the Rust export read by Rust, as well
as both directions of serial exchange at step 1 or 3. The two reference
tables retain a possible duplicate final sample under the existing
serial convention. See the [comparison code](../../pbs/planar_actions.py)
and [reproduction steps](../../TESTING.md#planar-point-actions).

330357 and 330358 used the wrong first-step assumption for seed 123
([#258](https://github.com/LifeWorks/GROOVE/issues/258)). C++ and Rust
both first bind at step 6 and switch at 7 for two planar points in
the switch case. Commit `11786abfa2008585e98c8fb5e8cd3e62a95179a9`
tests that history and the first-step path at seed 1. It changes tests
only. 330367 passed 748 serial tests and 330368 passed 646 functional
tests with overlap. The [receipts](receipts.tsv), [jobs](queue.tsv)
and [queue choices](scheduling/decisions.tsv) include both earlier failures.

The evidence concerns one centered site per particle and constant
populations. It does not establish contact-triggered conversion,
multisite assemblies or mixed reaction classes in one histogram.
