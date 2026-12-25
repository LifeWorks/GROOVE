# First absolute-coordinate projection for #359

Solver `fcf4d5f3` uses the two quaternion products and absolute
coordinates when a free soluble catalyst converts an upright planar
point in serial comparison mode. Keep the ordinary assembly projection
for other geometries. [347632](receipts.tsv) passed 24 directed cases.

[347634 and 347637](audit/receipts.tsv) used the same 72 archived starts
as [9mp](../9mp/README.md). The full run tables agreed with the previous
version, including all 48 failed exact import comparisons. The largest
unformatted final center difference increased to 5.995e-8 nm (rounded up).
Counts, observations, RNG and final XYZ still agree. This attempt
does not resolve #359. Use the [pose trace](../9mr/protocol.md) to
identify where the difference first occurs.
