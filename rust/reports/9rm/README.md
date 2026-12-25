# Replaying all eight mixed declarations

[350091](350091.log.txt) repeated [9ri](../9ri/protocol.md) at
`a6551356336c44fb49fcc049649e68b1140c5edb`. It exited 1. All 640 Rust
text saves resume to exactly the native final state. The [634 accepted
imports](exchange.tsv) preserve all compared fields at the cut and
agree after native and rewritten restarts to step ten. The six
previously rejected survival records now pass. The [paired
check](../9rn/check.py) compares every row with the first run.

A conversion can leave a contact between a third point and the old
substrate in the original writer's list. For [#406](https://github.com/LifeWorks/GROOVE/issues/406),
the reader requires a distinct partner whose saved probability
identifies the conversion to the present state. It checks the old
binding kernel against the third point's entry before retiring that
entry. An absent witness or modified survival still fails.

All [six refused cuts](refused.tsv) have free A and B in product
state P with separation below 2 nm. These belong to
[#402](https://github.com/LifeWorks/GROOVE/issues/402). Distances
come from the original archived coordinates. The [frame counts](summary.tsv)
include overlapping suffixes and measure independent trajectories.
Preserving the state at the cut does not guarantee equal future motion.

[350097](350097.log.txt) passed 67 spatial checks, [350112](350112.log.txt)
921 serial tests and [350120](350120.log.txt) 801 release tests.
These sets overlap.

```bash
python3 -B rust/reports/9ri/check.py 9rm | diff -u rust/reports/9rm/summary.tsv -
python3 -B rust/reports/9rm/distances.py | diff -u rust/reports/9rm/refused.tsv -
```
