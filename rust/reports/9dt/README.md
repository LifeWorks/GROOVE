# P11 contact-state results

[Protocol](protocol.md) frozen at `5465d93` before sampling. The initial
input generator counted nine updates. PBS 317322 at `2c98937` stopped in
the first sample and produced no data. [#157](https://github.com/LifeWorks/GROOVE/issues/157)
was fixed by setting nItr to 11 and checking the duration before the run.
The solver, ten requested updates, seed list, margins and analysis stayed
the same. PBS 317323 passed 613 serial checks.

PBS **317324** at `180d75c` produced the same [raw table](metrics.tsv)
on 1 rank, 2 ranks with 2 threads each and 4 ranks with a grid change
after step five. Each layout has 24,576 rows. In order, each row gives
case, seed, four serial fields and four distributed fields. Each group
contains the H-state mask, the dimer mask, then the squared displacements
of A and B as decimal representations of f64 bit patterns. The first bit
corresponds to step one.

All [20 paired intervals](intervals.tsv) satisfy the prespecified margins.
Each interval includes zero. The table below gives distributed minus
serial at step ten, in probability units.

| Case | Outcome | Difference | Interval |
|---|---|---:|---|
| L | A now in H | +0.01477 | [−0.01028, +0.03982] |
| H | A now in L | +0.01538 | [−0.00966, +0.04042] |
| Bond | A now in H | +0.00854 | [−0.01571, +0.03280] |
| Bond | Dimer present | −0.00085 | [−0.01398, +0.01227] |

The mean normalized displacement differences range from −0.01421 to
−0.01147. The experiment covers these isolated two-point inputs over
one microsecond. Preserve the separate [competition bias](../9dk/README.md)
and the [original controls](../9cl/README.md).

317326 on `8ae9559` recalculated every interval and matched the layout
tables, the input correction and the [9dr](../9dr/README.md) and
[9ds](../9ds/README.md) checks to their original jobs.
Use the [PBS commands](../../TESTING.md#contact-state-ensemble) to repeat.
