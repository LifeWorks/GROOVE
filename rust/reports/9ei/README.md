# Surviving contacts after a competing join

The fixture starts A, B and C in a box or sphere. Seed 123 lets A bind B
on step 1 while a different site on A retains a free encounter with C.
In the serial file the latter has distance 7.893832966487952 nm and
weight 1. The saved survival probability depends on the rate used
before the join. The next draw uses that survival and the new mobility.
A split can reproduce a wrong trajectory exactly. The comparison also
uses an independent fresh C++ run.

| PBS | revision | comparison | matching rows |
|---|---|---|---:|
| [317479](conditional_before.tsv) | 895fc27 | auxiliary occupancy | 31/40 |
| [317487](conditional.tsv) | 80a4da6 | auxiliary occupancy | 40/40 |
| [317494](unconditional_before.tsv) | 02dd66f | four fixed rates | 40/80 |
| [317495](unconditional.tsv) | 3e95835 | four fixed rates | 80/80 |
| [317496](conditional.tsv) | 3e95835 | auxiliary occupancy | 40/40 |

[#171](https://github.com/LifeWorks/GROOVE/issues/171) extends earlier
chain handling to spheres and to mixed site counts. Undo links in reverse
order to find the former components of both ends. Track site occupancy
separately from membership and require each spectator state. Independent
tests rebuild all prefixes of up to four links for 6 products, 16 masks
and both orientations. The earlier nine failures all took an extra bond
at step 2 and a third at step 3. In C++ the single bond remained.

[#172](https://github.com/LifeWorks/GROOVE/issues/172) includes competing
unconditional products. Before the fix Rust omitted the live record in
40 cases. The omission changed step 2 in 20 runs at rates 1e4 and 1e7.
At 1 and 100 it was visible only in the saved record. The other 40 cases
use seed 17 without the join. The archived table of 317494 labels the
redundant input rate column omitted in the original header. The checker
validates both digests and every data row. The current driver emits the
rate once.

The two references are 316507 for boxes and 311745 for spheres. The
final 120 cases and 360 continuations pass. 317502 at da05cb1 verified
the original files and the corrected records. 317488–489 passed 640
serial and 551 overlapping functional tests. 317490–492 reproduced
the [conditional rates](../9eh/README.md) and [two additions](../9eg/README.md).
317497–498 passed 641 and 552 checks. 317499–501 reproduced both
additions and the [96 stateful partner cases](../9ca/README.md).
See [replay commands](../../TESTING.md#encounters-after-a-competing-join).
