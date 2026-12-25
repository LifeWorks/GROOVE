# Stock point restarts with dynamic bonds on spatial workers

[348652](receipts.tsv) on capybara used solver `ce616c25` and driver
`adaca60a`. The [19 stock origins](protocol.md) contained 21 dimers
and four free encounter records before repeating with a second seed.
At each origin a four-rank save restored every ID and state, position,
partner, encounter distance and weight from the corresponding serial
record. The [two weights](contacts.tsv) for history-3 are
0.9889822267275115 and 1.0580635151101176.

* All [266 distributed segments](origins.tsv) passed. The 1,578 output
  frames include 38 saves at the exact starting step and 76 manifest
  returns from the middle. The 1,350 checkpoints include 38 such
  origin saves. In each matched segment the trajectory, counts and
  histogram agreed across layouts. All saved groups were compared
  where their times coincided. The 874 owner changes count individual
  particles over repeated segments including repartition.
* [326 direct frames](bonds.tsv) at seeds 19 and 53 began with 42
  bonds in total, added 122, released 146 and ended with 18. The
  [68 saved encounters](contacts.tsv) count each step once per seed
  and original checkpoint, even if several layouts save that step.
  These cuts can overlap and are intended for transport checks.
* The two [original encodings](../9pm/README.md) initialize new
  distributed streams. The paired serial generator was used to read
  the stock file and establish the native baseline at the same step.
  Contact state conversions and changing populations need other tests.

Verify the [summary](summary.tsv) and repeat using four available
MPI cores on one node.

```bash
python3 -B rust/reports/9pn/check.py | diff -u rust/reports/9pn/summary.tsv -
qsub -q "$Q" -v REVISION=ce616c256782437627a93f82f3d8fc2a60312e08,DRIVER=adaca60a17b2ccbc6a3d0db6df49e9d80475e4e9 rust/pbs/rank_bonds.pbs
```
