# Cross-face binding, migration of a bound pair and release

[348059](348059.log.txt) used solver `0805511e` with driver `231f69d0`.
[Both orders](summary.tsv) passed the 13 segments and 51 frames per
order. At step one the converted point and AP2 start on different
ranks. At two they bind on rank 2. In the uninterrupted four-rank
run the pair moves to rank 3 at step three. The attached point moves
from x = −0.15504 to +0.14345 nm. At the step-three cut both endpoints
and the other two particles are unchanged on two ranks with two
workers each. At four the P edit releases AP2. The point remains P
through ten.

[check.py](check.py) reads [all rank records](trace) for both the
four-rank trajectory and the two-rank return, including empty owners.
The [merged comparisons](domain_anchors.tsv) retain counts, events,
poses, transition samples, labels, complexes and CIF coordinates.
This extends the directed P9/P10 evidence for #101. The placement
was selected using 9nv. It does not estimate a crossing probability.
