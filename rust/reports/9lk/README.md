# Distributed compartment transfers

Run [this protocol](protocol.md) on solver `097ec2e8`. Open MPI and
hybrid use one node with up to four processes. [346959](346959.log.txt)
stopped on a zero-step history assertion in driver `c1290dff`. The
[first writer](first/one.txt) changed at [the hold](first/stop.txt).
An empty contact history has no earlier rate dependency. The
[corrected driver](../../pbs/domain_passages.py) at `f99b7c39` requires
the current writer in that field for these controls. The existing
pending-contact checks remain separate. See
[#339](https://github.com/LifeWorks/GROOVE/issues/339).

[346969](346969.log.txt) passed all 33 segments. Twenty-one used
multiple ranks. Across all segments including repeated trajectories,
the [summary](summary.tsv) counts 38 transfers, 16 joins, 8 releases
and 57 migrations. Two joins spanned processes and three migrations
carried bonded bodies. The [step events](transfers.tsv) agree with
the dense frames and [per-run digests](domain_passages.tsv).
The three starting poses each use seed 123. This comparison supports
deterministic agreement only.

Run the [compact audit](check.py) from the repository root.

```bash
python3 -B rust/reports/9lk/check.py | diff -u rust/reports/9lk/summary.tsv -
```

See the [reproduction commands](../../TESTING.md#spatial-compartment-transfers)
and [receipts](receipts.tsv). Keep the earlier zero-exit and failed
results together when preparing the next regression.
