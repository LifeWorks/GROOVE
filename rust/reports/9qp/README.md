# Independent domains from original competing plane trajectories

[349249](receipts.tsv) read the two [original cuts](../9qo/README.md)
for the same 24 selected seeds. Solver `5ab12e5b` and driver `08f860c8`
processed 48 origins. All 19 printed points match each cut within
`5.01e-7`. The first state and all three route counters agree with
the corresponding original prefix. One and four owners agree on
every reported output digest, and all 48 step-five restarts on two
owners with two threads reproduce the unbroken tail.

[Across 1,104 frames](stock_paths.tsv) the [independent check](check.py)
finds two U to P transitions, one shortcut and one completion from
P to Q after step one, counting each unbroken trajectory once.
The step-four starts preserve all four histories through step ten
with no further conversion. A restored cut starts its own distributed
streams. These selected trajectories cannot estimate a population
frequency or demonstrate agreement with future original draws.
See [9qi](../9qi/README.md) for the separate sampling study.

```bash
python3 -B rust/reports/9qp/check.py | diff -u rust/reports/9qp/summary.tsv -
```
