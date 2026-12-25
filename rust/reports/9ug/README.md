# Rate edits with free, contact and release-triggered changes

On `e3c3b949`, jobs 360664, 360665 and 360670 passed all 216 paths
and 1,296 saved stages. See the [protocol](protocol.md),
[launches](queue.tsv) and [receipts](receipts.tsv). Each directory
([one](one/stages.tsv), [zero](zero/stages.tsv), [back](back/stages.tsv))
covers six input permutations, three starting arrangements, two
seeds and two label choices. The contact arrow can be forward only,
reversible with zero reverse rate or reversible with active return.

The tests compare separate and combined counters, including the saved
free contribution, reaction indices, rate changes, signed events,
native restart, serial text restart and random state. None of the
starting configurations retained a bond at the first edit. See the
[held case](../9uh/README.md) for a forced release. Replay these
checks using the [joint summary](../9ui/summary.tsv). Stock-reader
differences remain recorded in [9ue](../9ue/README.md).
