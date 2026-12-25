# Cross-layout restarts from captured rank files

[348614](receipts.tsv) ran 308 segments on `2f4567e4` using the
[archived rank-zero files](../9ou/rank_inputs.zip). Both rates used
steps 1 through 11. All [220 worker trees](rank_workers.tsv) matched
their serial references across all 13 files. The eight direct modes
include serial, four Rayon threads, two replicas, one and four
resident ranks, four local-motion ranks, and two ranks with two
threads each in spatial and block ownership.

The [1,528 count rows](summary.tsv) include restart origins and 32
segments without advances. Every row conserved 108 particles and
matched the serial interval at the same absolute time. The additional
cut at floor((k+11)/2) generated 44 native and 44 text-format
continuations, counting both serial and worker arms. All 88 ended
with the uninterrupted native file, random state and final coordinates.
The comparison uses deterministic execution after import. The
[historical two-pass difference](../9ox/README.md) remains visible.

```bash
python3 -B rust/reports/9oy/check.py | diff -u rust/reports/9oy/summary.tsv -
qsub -q "$Q" -v REVISION=2f4567e4bbeb4cc22814dd9d8d97186e23cf1b33,DRIVER=e0dcee08d9154c323ecc5b5829b6926646b02639 rust/pbs/rank_workers.pbs
```

Choose a queue with four free cores on one MPI-capable node.
