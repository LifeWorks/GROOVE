# Planar point batches and mixed serial exchanges

With `2beb7cfe0b556dbbb6d1b077d6c29fd1ffd3f428`, every trial of a
new planar point uses the lower face. Jobs 318012 and 318013 passed
699 and 605 checks with some overlap. See the [replay commands](../../TESTING.md#constrained-point-additions).

## Repartitioning after each edit

The distributed driver starts with B and D, adds ten U and six G,
then eight E. The [flat model](flat.tsv) confines all five types to
the lower face. In the [mixed model](combined.tsv), D and U remain
soluble. Each variant and seed runs 18 segments from one to four
ranks, including seven edits at a fixed step. Direct and staged
paths agree on frames, counts, observables and changes.

| Job | Segments | Added | Retries | Bound pairs involving new IDs across frames | Histories at fixed-step edits |
| --- | ---: | ---: | ---: | ---: | ---: |
| 318026 flat | 144 | 960 | 413 | 1,417 | 95 |
| 318027 mixed | 288 | 1,920 | 121 | 1,414 | 342 |

318014 and 318015 at 180a35c saved all 144 rows each before failing
their coverage checks. [#213](https://github.com/LifeWorks/GROOVE/issues/213)
identified a requirement for state-switch history in a stateless
model. At 214968a the driver checks the previous rate in saved
histories, requires zero state switches and adds seeds 2, 3, 7 and
123 to the mixed suite. These add six simultaneous conflicts. The
original seeds 1, 17, 832 and 5 reproduce every earlier row.

## Projected sweep

In 318017 at 834761a the C++ to Rust paths all matched, while [14/16
returns](first.tsv) matched. Seed 2 with the history parent diverged
in both edit orders. On step 5, point 3 sweeps against 16 just after
16 binds to 6. Their [old projected distance](projection.tsv) was
1.493 nm, with 2.405 nm between centers. The projected value is
inside the 2 nm contact radius. The extra retry changes the random
index from 22 to 34. [#212](https://github.com/LifeWorks/GROOVE/issues/212)
uses the projected distance for this serial compatibility case.
Default simulations still use the three-dimensional distance.

At `1a50cacb758b9067127b24f437f3a1c6c7af47cd`, 318029 matched
[16/16](fixed.tsv), including [64 checkpoints](prefixes.tsv) and
256 random states. 318030 and 318031 passed 701 and 606 checks.
318043 regenerated the prefix and projection evidence. 318068
at `290344f299cef41a336b2bdf373f720b48eed18e` checked the
original files including all 4,776 rank shards. The flat serial
reference exceeded 45 seconds in 318016 and 720 seconds on return
in 318021–318024. These attempts are outside the 16 mixed returns.
