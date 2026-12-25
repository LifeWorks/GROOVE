# Switching an auxiliary site on a bound pair

[335862](335862.log.txt) used solver `69c7067` and driver `51e85be`.
All [120 intervals](conditional_domains.tsv) passed. Each of the
[12 cases](summary.tsv) has one association at step 1, a change at
a2 in step 2 and a catalytic release to a1~P in step 4. The bond
remains intact at steps 2 and 3. Six starts bind B, six bind C.
Every case moves at least one bonded member between owners.
The 2x2x1 grid splits A from B in four cases. C and A start on the
same owner on that grid.

[335866](335866.log.txt) used the same solver and [driver](check.py)
at `97fc02c`. It placed a cut in z to separate A from both possible
partners. All twelve new joins crossed owners. Their seven output
digests each agree with one rank. The job also read the twelve
[two-rank NRAM3 checkpoints](cuts.zip) written at the second rate
edit. All twelve four-rank continuations through step 10 matched
the original results in seven output digests and ten event and
exchange measurements per continuation. No original job directory
is required to repeat this check.

The comparison is between distributed executions. The [serial
comparison](../9ja/README.md) holds a2 fixed. It tests conditional
rate selection against the original program. See [the protocol](protocol.md),
[receipts](receipts.tsv) and [commands](../../TESTING.md#distributed-conditional-release).
