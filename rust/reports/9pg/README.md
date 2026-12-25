# Distributed histories after plane convergence

The [two jobs](receipts.tsv) run the [same solver](../9pf/README.md)
as the deterministic controls. Here the seed is 123 and the step
decisions use the regional solver. The [summary](summary.tsv) is
based on the [stop](stop_events.tsv) and [slow](slow_events.tsv)
per-frame state lists and the merged file checks in [348629](stop.tsv)
and [348630](slow.tsv).

Each schedule covers 30 starts, 270 run segments and 1,140 frames.
Recounting by initial ID gives 21 U to P, 21 Q to P and three unchanged
starts. The two-channel placement allows two events per start. No
point counted a conversion for an initial P. Every named label
matched the subset of edges that carries it.

All 90 equivalent layout comparisons per schedule matched the eight
merged outputs. Transfers include same-step relaunches and a change
from the advanced four-rank run to the last three-rank suffix.
There were 534 migrations on each schedule. Compare physical histories
separately from the [deterministic worker files](../9pf/README.md).

```bash
python3 -B rust/reports/9pg/check.py | diff -u rust/reports/9pg/summary.tsv -
rev=0e3a71069ab2a24f108fcf90d518aa8b9a98cc99
driver=00084ed85571c9e5106b350eff352db5d56662d7
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",REGION_PLANE=1,PLANE_INITIAL=1,PLANE_JOIN=1,PLANE_EDIT=stop rust/pbs/domain_assemblies.pbs
```

Repeat with `PLANE_EDIT=slow`, selecting current MPI resources separately.
