# Deterministic worker changes after point removal

At `e9ecf9eb6658d4648b36115aed9b66e9de94560c`, jobs 330329 and
330330 each test three declaration orders and seven starting conditions.
Each case runs 14 segments. Full directory hashes cover the native and
serial files as well as scheduled and final output. The 210 segment
comparisons in each geometry require identical contents to the named
reference. The final native state must also agree with uninterrupted
serial execution.

| Geometry | Segments | Output files | Cases using v47 at step 2 | Population profile rows | Contest rows |
|---|---:|---:|---:|---:|---:|
| [Box](box.tsv) | 294 | 7,686 | 9 of 21 | 570 | 99 |
| [Sphere](sphere.tsv) | 294 | 7,686 | 12 of 21 | 570 | 39 |

The worker layouts include serial, four Rayon threads, two replicated
ranks, four ranks with local contacts, two ranks with two threads each
and one rank with four threads. The cut at step 2 goes from hybrid to
local MPI, then back through native and serial imports. Each full local
or hybrid run must have the expected owner and step in every free
population profile. A forced free sink must report one deletion on the
first step and zero afterward. Later coupled releases belong to a
different pass. See [#254](https://github.com/LifeWorks/GROOVE/issues/254).

330328 expected a signed change of −1 in the cumulative counter.
That label starts at the original population of one. 330332 checks both
one and zero and passes 743 serial checks, including the six-step
rotating transfer with a surviving bond. Keep the original failure in
the [receipts](receipts.tsv). See the [queue](queue.tsv), [choices](scheduling/decisions.tsv),
[commands](../../TESTING.md#shared-point-actions) and
[independent spatial owners](../9hv/README.md).
