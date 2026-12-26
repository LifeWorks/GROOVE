# Original stock states and four remaining reverse returns

Use only the archived 9ud active and zero-rate inputs, the 9ue
comparisons, and the four first differing resident steps from 9vs.
This is the companion to [9wx](../9wx/protocol.md). It checks the
other reader direction and the resident cases. Do not modify the
reference executable, the original files or any equality criteria.

1. Pair 36 active stock paths with their existing zero-rate paths.
   Verify the complete state, bonds, coordinates, labels, event counts,
   bins, history records and generator of each of the 360 cuts. Require
   all serialized data outside the declarations to agree. Check exactly
   which reaction parameter changed. Tie those cuts to the passing
   zero-rate import and tail records, and distinguish the six rejected
   active frames. Keep all active comparison totals.
2. For each of the four step-nine resident archives, compare the Rust
   continuation against the saved Rust result. Using the same incoming
   cut and generator, disable only the reverse direction of catalyst C
   in a local diagnostic continuation. Compare both to the archived
   unmodified C++ output. Check all five fields at 1e−10 nm and the
   actual U/P states. Retain the original rate and output for delivery.
   Keep the isolated selector and attribution panels in 9vx, including
   the incomplete joint panel. No further joint runs are part of this test.
