# Original and Rust decisions with the A-C condition

[PBS 367652](367652.log.txt) ran [d2b2f952 with driver 50b89823](queue.tsv).
The [comparison](../../pbs/condition_append.py) uses the unchanged
serial program from 316507, the trimer coordinates and seed 123
from [the test](../../tests/rigid_rates.rs). The [archive](cases.zip)
includes all three original input directories, the cut, return log,
count trajectories, XYZ, observations and subsequent generator records.
The extra A-C condition requires A's first site to be occupied. A-B
binds at step one.

[All 47 rows](branches.tsv) agree on the counts, XYZ and first 4,996
generator bytes relative to the original full input. Ten rows are the
reference, ten are Rust with the guard always present, and three nine-row
suffixes are the original restart with `-a`, Rust from a native cut and
Rust from the original cut. All have exactly one bond through step ten.
This independently resolves the failed two-bond expectation in #474.
The comparison uses the original trace without modifying its coordinates,
rates or outcomes.
