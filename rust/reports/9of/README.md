# Binding and release of both added residents

[348186](348186.log.txt) uses solver `06c6a677` and driver
`4e1281d7`. The [protocol](../9oe/protocol.md) is unchanged after
[#384](https://github.com/LifeWorks/GROOVE/issues/384). Read the
two labelled products and native bond count before the first sample.
Compare them with CT and DJ in the observable stream at later cuts.

| Starts | CT | DJ | Native cuts | Serial cuts | C++ returns | Transfers after reopening |
|---|---:|---:|---:|---:|---:|---:|
| 12 unchanged | 0 | 0 | 60 | 60 | 36 | 60 |
| 12 at contact | 12 | 12 | 60 | 60 | 36 | 44 |

All 24 new bonds formed at one. The first branch retained them to
ten. Turning off binding and enabling release at one in the second
branch removed all 24 by two. The third branch also reactivated
transfer at two. All five restart comparisons per initial condition
agree on copy numbers, observables, trajectories, final coordinates
and generator state. Native restarts also match at the endpoint.
The three stock returns per start use the reader conventions in
[9ny](../9ny/README.md). [check.py](check.py) reconstructs
[summary.tsv](summary.tsv) using the [contact distances](contacts.tsv)
and [return outcomes](returns.tsv).
