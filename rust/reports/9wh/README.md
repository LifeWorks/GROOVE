# One free return on resident points

[365772](365772.log.txt) on `68a8b4300b8cfa96b1496e1d8ea7df73356bd5a3`
passed the exact test followed by all 52 tests in `gui_pairs`. The
targeted check is part of the module count. See [placement](scheduling/decisions.tsv),
[arguments](queue.tsv) and [receipt](receipts.tsv).

For [#455](https://github.com/LifeWorks/GROOVE/issues/455), a free
declaration is introduced at rate zero with no extra templates or
contact rules. A later file enables it without adding a second rule.
After each edit the native and serial restart snapshots agree,
including immediate returns to the final schedule.

For [#456](https://github.com/LifeWorks/GROOVE/issues/456), the original
[failures at 365005 and 365011](../9wg/README.md) counted the initial B
copy twice in the shared case. The [initialization rule](../../src/simulation.rs)
keeps the first declaration's baseline. The contact initializes touch
at zero, so both the second and third lines must read 0 then 1.
When back is declared separately, it begins with one B and increases
to two, while touch stays zero. Both headers and the complete time series
are asserted. The solver and reference data were unchanged in this fix.

From the repository root, use an eligible queue with four free cores.
```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION=68a8b4300b8cfa96b1496e1d8ea7df73356bd5a3,FOCUS=gui_pairs,CASE=add_free_recovery_by_itself_then_edit_the_rate_on_resident_points,MODULE=1 rust/pbs/parity_focus.pbs
```
