# Deterministic worker transfer after plane convergence

[348628](receipts.tsv) ran solver `0e3a7106` with driver `00084ed8`.
All [1,080 segments](multi_workers.tsv) on the 60 selected starts
completed. The [worker schedule](../9lt/check.py) includes both
edits at step one, a cut at five, a change in ownership, serial reimport,
Rayon, MPI and hybrid continuation. [660 pairs](summary.tsv) matched
on every file. Each of the 60 final native digests matched its own
direct continuation. The text reimport checks counts, observations,
trajectory, final coordinates and the generator.

```bash
python3 -B rust/reports/9pf/check.py | diff -u rust/reports/9pf/summary.tsv -
rev=0e3a71069ab2a24f108fcf90d518aa8b9a98cc99
driver=00084ed85571c9e5106b350eff352db5d56662d7
qsub -q "$Q" -v REVISION="$rev",DRIVER="$driver",POINT_SET=plane_initial,PLANE_JOIN=1 rust/pbs/point_workers.pbs
```

Select four MPI cores on one node. The [9pe original comparison](../9pe/README.md)
includes these starts under additional seeds and edit combinations.
