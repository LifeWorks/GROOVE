# Rust import of the original rank-zero records

[348549](receipts.tsv) used the [9ou archive](../9ou/rank_inputs.zip)
on `2f4567e4` with driver `86b61ecb`. The corrected invocation omits
`--serial-neighbors` for independent particles. The archive includes
step 12 of the original MPI run. Serial can advance only to step 11
on these inputs. Use the 11 origins per rate from steps 1 through 11.

All [22 imports](origins.tsv) recovered the expected time, counts
and GSL sequence. The checks compare the 624 words and cursor,
4,996 bytes in this build. All 132 count rows conserve 108 particles.
At all 22 cuts, the native reimport matched counts, trajectory, final
coordinates, generator and native checkpoint. The serial reimport
matched the same files except that the native checkpoint was outside
its comparison.

Only [66/66 stock and 14/66 accelerated rows](summary.tsv) agree
with the corresponding **historical MPI** counts. Each total includes
11 initial rows. Neither rate matches the historical final generator
on any of the ten positive-length continuations. See the [two state
passes](../9ox/README.md) under #389. The archive describes one owner.
It provides no evidence for merging multiple rank files.

```bash
python3 -B rust/reports/9ov/check.py | diff -u rust/reports/9ov/summary.tsv -
qsub -q "$Q" -v REVISION=2f4567e4bbeb4cc22814dd9d8d97186e23cf1b33,DRIVER=86b61ecb92c8ac91b0c77fcfac0b79fc76b88290 rust/pbs/rank_origin.pbs
```

Choose `Q` using current free capacity and backlog. The job consumes
only archived source and data.
