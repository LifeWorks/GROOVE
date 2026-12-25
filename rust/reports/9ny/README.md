# Two additions between transmission rate changes

[348085](348085.log.txt) uses `06c6a677` and driver `0cfe9a93` with
the [48 starts](protocol.md). At each start the third passage has F
inside twice and E outside zero times. The [history](history.tsv)
records the labels of every particle through ten. Count only
differences between consecutive saved labels, starting with the
first frame after both additions. The step-one transfer in the
parent precedes that first frame.

All 384 native cuts and 384 serial reimports agree on the five
files compared in [compartment_add.py](../../pbs/compartment_add.py).
The native endpoints also match byte for byte. All 24 fresh imports
from 316507 and 96 returns at three and six pass. The returns use
the original continuation conventions for counts, observable
headers, repeated last frames and generator state. The other 24
parents include residents and retain [#335](https://github.com/LifeWorks/GROOVE/issues/335).

[Recounting](check.py) the [batches](batches.tsv) gives the
[summary](summary.tsv). A through F give the species before each
transfer. There were 88 A to B, 85 B to A, 44 C to D, 36 D to C,
zero E to F and 14 F to E transfers. The original bond counts
sum to 24 across the starts, unchanged through each step-one cut.
These are repeated trajectories for checking continuations. They
share parents and seeds. See [9ob](../9ob/README.md) for the other
direction of the third route.
