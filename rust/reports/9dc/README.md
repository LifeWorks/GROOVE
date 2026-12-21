# 9dc · Ordered point additions and contact rate changes

[Native parent selection](https://github.com/LifeWorks/GROOVE/issues/139)
and [transition scheduling](https://github.com/LifeWorks/GROOVE/issues/140)
were corrected in `813570a8024ef59c531d639e0a4334f5bbd1c008`.
The [serial reader](https://github.com/LifeWorks/GROOVE/issues/141)
now validates the C++ parent before applying Rust additions. The latter
change is in `ecf2d487e98bd29e95424485e39898579409cac0`, the solver used
for both the [continuations](edits.tsv) and [MPI comparison](parallel.tsv).
The driver is `52e175cfb2b8c08c4b51851dd08116528859c6cc`.

| Job | Queue | Result |
| --- | --- | --- |
| 317188, 317192 | capybara | 588 serial CI tests and 499 overlapping release checks at 813570a |
| 317189, 317190, 317191 | capybara | [16 point](point_add.tsv), [16 variable population](dynamic_add.tsv) and [48 rate](macro_rates.tsv) controls at 813570a |
| 317193 | capybara | 588 serial CI tests at ecf2d48 |
| 317196 | maggard | 136 sequences, 1,280 observations and 464 transition output times |
| 317198 | capybara | 408 deterministic MPI segments and 6,056 matching files |
| 317202 | capybara | [Rechecked](check.py) original tables, output files and snapshots |

The first 24 inputs use two GUI pair models from 317146 with native
and C++ parents after steps 1, 4 and 8. These cases include two
additions, inherited and changed transition schedules and a rate change
on either side of an addition. Direct C++ import with the edits and
conversion to native before edits matched byte for byte. Only six final
C++-parent states matched their native-parent counterpart exactly.
The other 18 differed by at most 3.56 × 10⁻¹⁵ in center coordinates or
encounter distance and weight. In the initial 317195 comparison a
weight differed by 2.22 × 10⁻¹⁶. Driver 52e175c compares these three
kinds of values to 1e-13 and compares all other fields exactly.
Reported coordinates, events, counts and transitions matched.

The other 112 cases use the labeled box and sphere inputs from 317163.
They cover editing then restoring the original rates before motion,
keeping a new rate or disabling the reverse direction. The 16 additional
box continuations also extend the population twice. All prefixes saved at
the same time matched applying all edits in order. Each continuation also
matched after a later native split. The no-motion rate reversions matched
all original output files except the changed checkpoint identity.

Each case ran on four ranks and split between four ranks and two ranks
with two threads. The counts of matching files are 2,064 continuous,
1,992 first and 2,000 last. These are deterministic comparisons. Keep the
expanded contact state in a native checkpoint. See [commands](../../TESTING.md#contact-rate-and-template-continuations).
