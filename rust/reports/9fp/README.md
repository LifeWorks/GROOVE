# Two planar addition batches with a rate edit

Four seeds, two edit orders and two parents give 16 cases. The simulation
starts with two particles and ends with 26. See the [commands](../../TESTING.md#planar-serial-controls),
[per-edit checks](prefixes.tsv) and [checker](check.py).

## Original rates

The [timeouts](timeouts.tsv) retain all 16 results from 318053–318067
and 318069 at `2caee598e2bbd729fb84020d615b509a8eb103d4`. Each reference
process had 3,600 seconds. For the eight history parents the Rust native
resume and import of the C++ parent agreed. The C++ return timed out.
All eight release parents timed out before their first reference snapshot.
These comparisons remain incomplete under [#222](https://github.com/LifeWorks/GROOVE/issues/222).

## Matched-rate control

The [16 serial jobs](moderate.tsv) used the unmodified 316507 executable
and `694fcc45763b2f9a62fc4b7440f143a833d3648e`. The high rates were set
to the history input rate 988.19. Both directions, the native split and
the edit sequence agreed. Job 318185 used a reference copy with independent
radius calculations and reuse of identical tables. The [comparison](comparison.tsv)
covers 59 reference files per case, 944 total. RNG matches cover the
first 4,996 bytes of each 5,000-byte record. 318216 assembled the tables
and 318482 verified them against the retained jobs.

318477 used the original integrator and survival object files. All
352 [radii and values](rate_988.tsv) exactly reproduce the moderate-rate
table. Rows 291, 338 and 345 (one-based) have negative values, preserved
for [#229](https://github.com/LifeWorks/GROOVE/issues/229). No sign
correction is applied to this evidence.

## Diagnostics at high rates

318192 reached the one-hour C++ return limit even with the independent
radius calculations. Another diagnostic, 318490, computes each integral
when its interpolation pair is first requested. It checks the 318147
return against 25 reference files and 100 distinct table values before
trying the return from 318053. These jobs use isolated copies of the
reference code. Keep their timings separate from the original executable.
