# Tracking the first change in serial molecule order

[337359](337359.log.txt) used `aaa719e` with the [337211](../9jt/bridge/337211.log.txt)
standard and diagnostic controls. The [480 comparisons](order.tsv)
retain five runs for each directed box case, including a fresh start,
identical step-zero restarts with and without RX1, and tagged returns
from steps 2 and 6. Check the [individual frames](frames.tsv) before
interpreting final coordinates.

The fresh and untagged step-zero controls have the same match counts.
The tagged step-zero diagnostic reduces full-history motion differences
from 37 to 19 out of 48. Some output still permutes on the retirement
step. For example A to B, seed 17 with direct removal at step 4, has
A A C in XYZ where the tagged restart reports A C A. This is
[#303](https://github.com/LifeWorks/GROOVE/issues/303). See
[9jv](../9jv/README.md) for the corrected outputs and the outstanding
#164 trajectory results.
