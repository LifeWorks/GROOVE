# Mixed planar point conversions

PBS 356752 used `d7c8d724` and the unchanged [9st](../9st/README.md)
archive. After #423, all 400 Rust cuts resumed identically. Among
320 cuts from completed original runs, 311 passed the direct read,
immediate re-export and native continuation checks. Nine have two
unbound particles closer than the 2 nm contact distance (#402).
Eighty additional cuts came from failed stock runs with incomplete
partner or rule records (#422, #424). The strict comparison exited 1.

All 80 one-way fresh frames matched the original in all five fields.
Only 34 of 240 reversible frames did. Compare the [directional
control](../9sz/README.md) for #130. An exact import compares the
two Rust continuation paths. The [summary](summary.tsv) also counts
their later agreement with the original solver separately.

PBS 356762, 356770 and 356778 passed 69 distributed, 931 serial and
810 release tests. [9sv](../9sv/README.md) preserves the failed first
run. Reconcile both runs, 9sy and 9sz from the repository root.

```sh
python3 -B rust/reports/9sw/check.py | diff -u rust/reports/9sw/summary.tsv -
```
