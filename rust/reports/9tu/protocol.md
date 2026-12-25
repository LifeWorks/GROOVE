# Stock point dimer histories with two or three encounter classes

Use the unmodified serial 317103 binary and the GUI one-site point
template. Set b for A+B in solution, m for C+D with D on the lower face
and p for E+F on the lower face. Keep the six particles in all cases.
Place each pair at radius 2, far from the other two pairs. Inactive
classes retain their two independent spectator molecules. Run bm, bp,
mp and bmp with seeds 1, 2, 7 and 123, ten steps apiece. Reverse
declaration order for the latter two seeds. Use the same rates 988.19
and 1e9 in all active rules. Preserve every return status including
timeouts at 400 seconds per process.

Capture inputs, checkpoints, RNG records, raw event tables, bound
pairs, copies and XYZ. Require ten paired snapshots, successful exits
and the complete scientific output set on each control. Check Rust
separately for its own continuations, classification per actual bond
and the original reference histories. Keep all discrepancies.
