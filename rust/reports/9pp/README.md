# Audit Cargo test selections against the pinned candidate

[348678](348678.log.txt) passed 15 compartment tests, compared with
13 in [348096](348096.log.txt). The [name comparison](selection.tsv)
shows the two additions in the transit integration suite. They cover
two residents and a third passage at the same cut, and the side and
transfer rules for additions. All 13 previous names remain, including
the library case in #370. [#394](https://github.com/LifeWorks/GROOVE/issues/394)
tracks the inherited expectation. Keep the original [9pa plan](../9pa/plan.tsv).

The [selection check](../../tools/round_selections.py) reads the
[serial log](348661.log.txt) including ignored names and the separate
[Rayon log](348666.log.txt). The predicted release names agree with
all 780 tests in [348662](348662.log.txt). [20 of 21 counts](counts.tsv)
agree with the frozen plan. The historical command returns 1 for
`9lh_directions`. The independent comparison exits successfully only
for exactly these two additional test names.

```bash
python3 -B rust/tools/test_round_selections.py
python3 -B rust/reports/9pp/check.py | diff -u rust/reports/9pp/selection.tsv -
python3 -B rust/tools/round_selections.py 9pa rust/reports/9pp/348661.log.txt --rayon rust/reports/9pp/348666.log.txt
```

Before freezing a new revision, collect the serial CI log for that
solver using PBS. Store the exact log under `inventory/JOB.log.txt`
in the new stage and add `"test_inventory": {"serial": JOB}` to
`config.json`, replacing JOB with the numeric job ID. Include the
separate `"rayon"` job when available. `round_review.py STAGE --check`
and the prepare job will recheck the selected counts. Keep inventories
for older protocols unchanged. Counts are a preflight check. Every
planned test job still runs on the chosen candidate.
