# Observing two added batches across five edits

Revision `a89a1134453b48970036d8d1bb78edb175f0bc55` repeats the
[rigid sequence](../9ek/README.md) in a box and a sphere. The five
prefixes change the A–C rate, add D, change the A–D rate, add E and
set the final rate. The first prefix retains native v39. Every
subsequent prefix uses v44, including those saved while edits remain.

| Scheme | PBS job | What a sample reports |
| --- | --- | --- |
| distinct | 318186 | Activated D and E in separate columns |
| shared | 318187 | Sum of both activated populations |
| overlap | 318188 | Same sum plus current A–D and A–E bonds |

Each scheme has 48 cases. One path applies all edits at the first
cut. The other runs D through step 3 before adding E. Both preserve
the counters accrued so far. Native files store only the cumulative
part. Serial files store the displayed total at the cut.

[The table](edits.tsv) records 288 paths. Per scheme the final
activation counts sum to 1,194 and 36 sampled frames have a live
A–D or A–E bond. Jobs 318193 and 318194 reconstructed 2,592 samples
from species counts, checked 864 native continuations, 1,008 imports
and 288 returns, and compared trajectories, populations, generator
state and transition matrices against the unlabelled job 318150.
The controls repeat the same physical inputs under different labels.
See [commands](../../TESTING.md#observing-added-rigid-bodies).
