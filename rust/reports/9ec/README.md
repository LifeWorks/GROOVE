# Turning a contact off and on before motion

In [#161](https://github.com/LifeWorks/GROOVE/issues/161), applying two
edits at once could bring back a pending encounter retired by the first
edit. Solver `4726652` walks the edits after the saved identity in order.
A disabled channel loses its pending history. A contact formed after
reactivation carries the new identity and can survive a later rate edit.
This rule is shared by native and spatial checkpoints.

PBS 317402 ran [264 native cases](edits.tsv), including all 200 from
[9eb](../9eb/README.md) unchanged. The 64 new cases disable and restore
a direction in a box or sphere, with optional additions and further rate
edits in the box. Each case compares direct use of the file list with a
save after each file. The 2,560 samples include 992 transition tables.
317409 compared [792 parallel segments](parallel.tsv) with those serial
files. All 11,432 files matched, including restart records.

317403 ran [460 spatial segments](rates.tsv), preserving every row of
[9dz](../9dz/README.md). The 100 new segments include a stop and restart
at step 1, further updates at steps 2 and 4 and changes of process grid.
The 4,120 sampled time points include 9,260 shards, 2,835 encounters and
2,683 weight updates with maximum absolute error below 6.67 × 10⁻¹⁵.
Twelve histories retired across the suite, four in the new uninterrupted
stop and reactivation cases. In the split case the earlier save already
removed them.

317404 passed 628 serial checks, 317405 passed 27 spatial checks and
93 MPI rows and 317406 passed 539 overlapping functional checks. 317412
at `f05afc9` checked the archived tables against the original spatial,
serial and parallel outputs. See [commands](../../TESTING.md#reactivating-contact-directions).
