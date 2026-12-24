# Two rigid partners share one catalytic switch

At `cea171a`, binding C+A consumed the declaration needed by A+B.
[Issue #249](https://github.com/LifeWorks/GROOVE/issues/249) is covered by
solver `a64c842f6d5e6be1a7eaf3185fff6ffe72d5d7c2`.
One A(a1~U) to A(a1~P) declaration supplies one free switch and one
counter. Each binding has its own ordinary release rate, catalytic rate
and endpoint. The free rule can be first, middle or last.

[Job 330308](queue.tsv) used driver `ed2daed1d39dcd187262d72b412c44a746d0b9c3`
with box reference 316507 and sphere reference 311745. These are the
same baselines as the earlier competition control. Each of the three
placements (box, sphere, near the sphere wall) has three declaration
orders, four rate choices and four starting conditions. The latter
include a B-only contact and three seeds with both partners nearby.

All [144 trajectories](shared_release.tsv) matched in species labels,
counts, printed coordinates and RNG state. A trace contains 11 samples.
A dot is unbound U, B and C mark the partner, and P is the final state.
First P followed B in 39 cases, C in 9 and a free step in 27.
The other 69 retained U. Declaration permutations are controls with
the same random seed.

Each run also matched at a native split and in both serial directions,
72 at step 1 and 72 at step 3. The five counter digits compare the live
bond total and cumulative switch count against the independently read
species counts in Rust, C++, native continuation, import and return.
330303 passed 739 checks and 330305 passed 639 with overlap.
See the [receipts](receipts.tsv), [queue choices](scheduling/decisions.tsv)
and [commands](../../TESTING.md#shared-release).

This case has two products competing on one site of a two-site body.
It does not cover population changes or a bonded graph
spanning several distributed owners.
