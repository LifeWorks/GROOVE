# Original controls for two substrates converging on P

The [two jobs](queue.tsv), 348626 and 348627, used `0e3a7106`, the
`9583ee10` test driver and the original 316507 executable. All 90
starts ran under [stop](stop.tsv) and [slow](slow.tsv) edits. The
[1,800 step rows](summary.tsv) track the decreases in U and Q by
particle and the increases in P by label. The first step contains
all changes in these directed tests.

| Per edit | Starts | U to P | Q to P |
|---|---:|---:|---:|
| First point only | 45 | 18 | 18 |
| Both channels positioned | 45 | 45 | 45 |

The other nine first-point controls start in P and never change.
Each edit matched stock initial counts, first counts, observations
and generator state. [Both schedules](check.py) matched on the
same starts. Across them, 720 native continuations, 720 serial
reimports, 180 stock imports and 360 returns to stock passed.

```bash
python3 -B rust/reports/9pe/check.py | diff -u rust/reports/9pe/summary.tsv -
rev=0e3a71069ab2a24f108fcf90d518aa8b9a98cc99
driver=9583ee10125c7267196e2e3da2c7a744906d726e
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",SUITE=plane_initial,PLANE_JOIN=1,REFERENCE_JOB=316507.bcm11,PLANE_EDIT=stop rust/pbs/site_switch.pbs
```

Repeat with `PLANE_EDIT=slow`. Select a queue for each submission
based on current resources. The original comparison needs the archived
316507 executable and digest, as in [9om](../9om/README.md).
