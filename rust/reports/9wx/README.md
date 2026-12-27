# Reverse selection after independent Rust writes

PBS [366329](receipts.tsv), [driver bd720bf7](queue.tsv), implements
the [registered diagnostic](protocol.md). It uses the original executable
from 317103, the inputs and cuts of [9uf](../9uf/README.md) and the
same 1e−10 nm comparison. See the [per-cut results](cuts.tsv), [all
affected frames](causes.tsv) and [job log](366329.log.txt). Each five-bit
result records state including partners, position, observable, formation
count and generator agreement in that order.

| Active case subset | Frames | State | Position | Labels | Associations | Generator |
|---|---:|---:|---:|---:|---:|---:|
| Previously equal cuts retained | 828 | 828 | 828 | 828 | 828 | 828 |
| 150 affected cuts reproduced | 792 | 726 | 6 | 726 | 726 | 18 |
| Combined original comparison | 1,620 | 1,554 | 834 | 1,554 | 1,554 | 846 |
| Same affected cuts, reverse disabled in the Rust diagnostic only | 792 | 792 | 792 | 792 | 792 | 792 |

The incoming archive and generator are identical within each pair. The control
with no C–B reverse activity reproduces the stock reader on every affected
frame, 396 per reverse index. A different generator can change positions before
it changes any count. The active results above retain those differences.

In [find_which_reaction.cpp](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/find_which_reaction.cpp#L52)
the reverse gate drops index zero ([#130](https://github.com/LifeWorks/GROOVE/issues/130)).
At index one the single-rate branch sets the forward relative reaction number
and the reverse flag, leaving the rate unset
([#451](https://github.com/LifeWorks/GROOVE/issues/451)).
[The caller](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_bimolecular_reactions.cpp#L107)
requires both values. This explains the same omission in both groups.
[9vx](../9vx/README.md) separates the gates and the modified selector's
label defect. [9wy](../9wy/README.md) checks the other direction.

[9uf](../9uf/README.md) separately shows that the unmodified reader and a
read/write round trip retain all 4,806 later frames from 966 accepted starts.
The six stock starts rejected under [#436](https://github.com/LifeWorks/GROOVE/issues/436)
remain recorded. The control changes no default rate, expected result or release code.
