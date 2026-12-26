# Encounter channels across immediate rate edits

The original [9ug](../9ug/README.md) and the [candidate](../9va/updates.tsv)
each cover 1,296 stages across three directions, six orders of declaration,
three starting arrangements, two seeds and separate or shared labels.
The [observed changes](history.tsv) affect 72 one-way, 48 initially inactive
reverse and 36 initially active reverse stages. Only the two checkpoint
digests changed. Random state, counts, edits, bonds, hits and association
counts agree on every row.

[374468](374468.log.txt) stopped after the first two directions. The
[first capture](partial.zip) is preserved. The observer assumed that
a channel retained its absolute index across both rate schedules.
In `back-cbf-both-123` the previous A-B contact is present at both
cuts. Its index is 1 in the reduced schedule and 2 when the previous
reverse contact still occupies a slot. [#571](https://github.com/LifeWorks/GROOVE/issues/571)
corrects the comparison at `9b6628ab`. It matches the particle pair and
requires the index specified by its schedule and declaration order.
The change affects the observer alone.

[374469](374469.log.txt) captured and replayed the [paired original files](pairs.zip).
All 156 differences contain a single additional B-C history record, including
its distance, weight and survival. Of these cuts, 84 carry the earlier rate
schedule at the immediate edit. Six renumber A-B. The reader requires both
native and PC1 writer identities and an exact match elsewhere in the records,
except for the native checksum. The [history rule](../../src/reaction.rs)
and [earlier recovery comparison](../9abv/README.md) explain why preserving
that information matters. The candidate producers 374440, 374442 and 374444
also required both continuation routes to return identical files. This
review did not re-execute those simulations.

```sh
python3 -B rust/reports/9aby/check.py
```
