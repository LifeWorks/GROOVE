# Domain decisions after adding two point partners

These grids use solver `b983f40e8fab3870d9665649329e49206c06df9e`.
Each starts with one S and one E. The first addition places 32 F at step 1,
the second 32 G at step 5. The four sets of rates and four seeds exercise
a free change or removal and release coupled to an old or new partner.
Steps 1, 3, 5, 7 and 9 change the partition or restart the trajectory.
The distributed random decisions are compared with one distributed
rank using the same model and seed.

| Action | Volume | Original | Verification | Segments |
|---|---|---:|---:|---:|
| Change | [Box](change_box.tsv) | 330352 | 330365 | 224 |
| Remove | [Box](remove_box.tsv) | 330353 | 330362 | 224 |
| Change | [Sphere](change_sphere.tsv) | 330354 | 330366 | 224 |
| Remove | [Sphere](remove_sphere.tsv) | 330355 | 330364 | 224 |

The four grids contain 896 segments, 2,688 frame observations and
5,056 rank checkpoint files. Each grid records six bonds to added
partners followed by six actions in the one-rank active and direct
segments. The [checker](../../pbs/domain_partner_add.py) validates
the actual peers, placement, site states, counts, events and histories
including the empty-history case. Each matched pair of complete
intervals has identical frames, counts, observables and event output.

The [original receipts](receipts.tsv) retain six nonzero exits.
330345–330348 omitted the event output setting
([#256](https://github.com/LifeWorks/GROOVE/issues/256)).
The checker in 330353 and 330355 expected a state tag on a stateless
removal ([#257](https://github.com/LifeWorks/GROOVE/issues/257)).
The final four jobs verified the archived input manifests and read
the original results without recomputing the trajectories. Both
change tables reproduce the originals byte for byte. Count each
grid once. See the [commands](../../TESTING.md#adding-point-partners),
[submission parameters](queue.tsv), [queue choices](scheduling/decisions.tsv)
and [compact verification](../9ia/check.py).
