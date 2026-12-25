# Deterministic workers with mixed plane origins

[348367](348367.log.txt) ran solver `f82fa876` with driver
`2dcd3a3d`. All 48 [starts](protocol.md) passed. The [record](multi_workers.tsv)
contains 864 segments and 528 exact comparisons of the complete
output trees including checkpoint bytes. In all 48 cases the
step-five split gave the same final native file as the direct path.
The hybrid serial import also agreed with the single-process import.

[check.py](check.py) uses the 9lt layout schedule and the 9om list
of initial identities to reproduce the [summary](summary.tsv).
The [regional jobs](../9oo/README.md) use separate random streams.
