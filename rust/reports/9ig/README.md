# December 24 common revision

The [protocol](protocol.md) fixed solver and drivers to
`5f7fe9a48d26a48aa7ce828c2216320185ae749b` at 15:58 CST.
The [final review](reviews/335394.log.txt) on PBS 335394 used the ledger
at `4b28c59`. The [297 comparisons](decisions.tsv) have matching PBS
and shell exit codes. All verdicts repeat the previous ones.
[Job 331366](protocol.md#observed-changes) also ran the deletion-order
test omitted from the original count of four (#264).

| Group | Completed | Exit 0 | Exit 1 | Tables |
| --- | ---: | ---: | ---: | ---: |
| 9gc main | 265 | 253 | 12 | 376 |
| Thread and hybrid supplements | 7 | 7 | 0 | 8 |
| Work after maintenance | 25 | 21 | 4 | 30 |
| Total | 297 | 281 | 16 | 414 |

The [comparison](comparison.tsv) has 403 exact table matches and 11
matches after excluding the recorded timing, usage and placement columns.
The [nine statistical controls](statistics.tsv) still pass 185 of 186
intervals, retaining the planar difference in #208. The other eleven main
nonzero exits cover one compartment case and ten surface cases.
[9hy](../9hy/README.md) retains three incomplete serial exchanges,
and [9ie](../9ie/README.md) retains the original header difference.
Follow #222 separately. The [reactive profile](reactive/summary.tsv)
includes 84 rank timings and 420 collective measurements.

[Raw outputs](raw.zip) hold 1,001 files by job and name, with 729
distinct payloads and 112,111,936 bytes of uncompressed result tables.
[Outcomes](outcomes.tsv) and [table hashes](tables.tsv) give the index.
The [15 interrupted attempts](attempts/issues.tsv) bring the total
to 312 producer launches. Their [49 preserved artifacts](interrupted.tsv)
are in a [separate archive](interrupted.zip). All four complete partial
outputs and ten shorter prefixes agree with the eventual tables
([comparisons](prefixes.tsv)). Keep #246, #247, #263 and #265–#267
visible. No completed statistical run was discarded.

See [producer submissions](queue.tsv), [receipts](receipts.tsv),
[scheduling](scheduling/decisions.tsv) and [review runs](reviews/queue.tsv).
Check the ledger from the repository root with
`python3 -B rust/reports/9ig/review.py --ledger`.
Run [round_replay.pbs](../../pbs/round_replay.pbs) to reassemble
the evidence from Git on a compute node. No original producer folder
is required for this replay. [335403](reviews/335403.log.txt) repeated
the complete comparisons, interrupted archive and reactive summaries
from `878b9b6` using only committed files.
