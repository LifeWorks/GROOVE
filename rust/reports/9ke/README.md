# Serial release in a spherical volume

In the B then C case with seed 1, the first release at step 7
translates C13 by 10⁻⁹ nm in C++ along x. A0 stays in place.
A subsequent join at step 8, release at step 9 and join at step 10
also affect A0. Its second site's final z coordinate rounds to
6.124610 nm in [340569](340569.log.txt) and 6.124611 nm in the
reference. See the [original poses](before/probe.tsv) and
[corrected poses](after/probe.tsv).

In [340641](340641.log.txt), `f58cdff` restores the displacement for
the serial compatibility mode of soluble assemblies when every
member and site fits in the sphere. The default spherical behavior
and anchors are unchanged. [All 24 starts](after/serial.tsv) and
48 cuts in both directions agree. The [240 frames](after/motion.tsv)
contain 28,998 centers and sites. The largest per-axis absolute
difference decreases from 4.983 × 10⁻⁹ to 8.349 × 10⁻¹⁴ nm.
The [summary](summary.tsv) counts frames exceeding 10⁻¹² nm.
Every frame preserves ID order, connectivity, site counts and the
generator fields. Retain [#308](https://github.com/LifeWorks/GROOVE/issues/308)
and its [original results](../9kc/sphere.tsv).

[340666](340666.log.txt) reproduced all 72 sphere starts from 9kc
with only those three XYZ and return verdicts changed. The earlier
[9jl](single.tsv), [9jt](distinct.tsv) and [9jz](sinks.tsv) tables
were byte-identical. [340647](340647.log.txt) passed 799 serial tests,
including a new whole-daughter wall test. [340657](340657.log.txt)
passed 689 overlapping functional tests. See [queue](queue.tsv) and
[receipts](receipts.tsv). Verify from Git with
`python3 -B rust/reports/9ke/check.py | diff -u rust/reports/9ke/summary.tsv -`.
