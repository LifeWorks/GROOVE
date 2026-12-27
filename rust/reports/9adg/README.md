# Deterministic MPI output and reversible single-step decisions

The [1.4 changes](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/9b9d46357c47c0c5f4b635f7da822e758d970c00) added six rank table families. The default Rust solver supplies the same six in optimized mode with `--rank-output`. Existing copy counts, histograms and CIF files retain their contract. [376212](376212.log.txt) stopped at the new Python reader's unsupported keyword after the first four table comparisons. [376213](376213.log.txt) validated the same solver using the complete matrix key sets and each row length on Python 3.9. It also passed 60 focused tests and Clippy. One opt-in test was skipped by the default test command.

## Frame ownership and replay

The original hetTrimer model uses 333 particles of each of three types. Apply the schedule in the [driver](../../tools/upstream_cases/rank_tables.py), enable the bond log and give the first association an observable label. In deterministic MPI all members of a component belong to the same rank. Every instantaneous count must sum to the global row, including rank-local observations. The coordinator alone records cumulative event counts, switch totals, matrices and lifetime samples. This is a global decision stream. Projecting prior events onto the current location of a moving component would reassign history. A logged bond change belongs to the first surviving endpoint, or to the coordinator when neither survives.

| Two ranks | AB total by output frame | Log entries by rank | Events, matrix rows, lifetime bins checked |
|---|---|---|---|
| 0–500 | 0, 5, 16, 25, 34, 41 | 60 + 58 | 6, 240, 240 |
| 500–999 | 41, 45, 49, 50, 52, 55 | 55 + 53 | 6, 240, 240 |

Copies, bound pairs and the AB observable agreed even within each partition. Rank logs preserved chronological order and the global multiset. All seven checked global files matched their counterparts in `mergeOUT` byte for byte. Counts and the complete log also matched uninterrupted serial output after removing repeated cut frames. The serial final native file and the two-rank split shared SHA-256 `c9e6b2c9240aacd8471883dbb95abffd21520ea48d45e77d8522d1e1873503b3`. [Earlier work](../9acn/README.md) covers the histogram family. The sharded solver has its own output and stream conventions.

## Reversible decisions

The saturated version of the upstream reversible single-body fixture gives 0, 200, 0, 200, 0 on each active site over five frames. The inactive A tag stays at zero. Serial and two-rank native files matched. A second draw per step would have undone each switch. The coordinator selects once and workers apply the prescribed moves. The sharded solver selects by step, particle identity and role in `src/distributed/space/dynamics/switches.rs`. Free switches precede encounter selection in `src/assembly.rs`.

For the other reversible paths see [the full upstream free case](../9acn/README.md), [centered and displaced equilibrium](../9acx/README.md), [conjugate records](../9acy/README.md), [lipid order](../9adb/README.md), [conditional lookup](../9adc/README.md) and [bound exchange](../9add/README.md). Repeat the affected free equilibrium check at candidate freeze. Retain the accepted equilibrium bounds.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=a8bb8364db7a33b15583838e54ffbcbc32518edf,CASE=rank_tables,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adg && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376213.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/rank_tables.py) writes individual commands, outputs and diagnostics under each job directory.
