# Classified bond events and continuation across grids

[359662](359662.log.txt) used `5cc82393` with driver `56d01b83`.
All [160 segments](segments.tsv) on the [registered decks](protocol.md)
matched across owners and threads. The 400 rank starts include single
ranks, two hybrid ranks and four MPI ranks. The 1,232 observed frames
include shared endpoints of successive segments. The verifier reconstructs
all six classes from partner changes before comparing count files,
rank events and the bond log. The initial event row at every cut is
zero, including when some partners are already bound.

The recorded segments contain 603 formations, 639 releases, 184
cross-rank formations and eight transfers of intact dimers. Totals
include repeats and continuations. Imported runs may start with
occupied bonds. The independent distributed streams compare a
serial point snapshot with its corresponding serial text origin
at a common new seed. See [submission](queue.tsv) and [receipt](receipts.tsv).
