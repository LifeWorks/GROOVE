# Separate forward and reverse declarations in mixed planar runs

Follow the directional control in [9db](../9db/README.md) for #130.
Use the 24 completed mixed inputs with a reversible conversion in
[9st](../9st/README.md). Explicitly declare the two arrows at 988.19
and 99.15. Label them up and back. Keep the free down declaration,
if present, in its original position relative to both contact rows.
Keep the geometry, original positions, four seeds and GSL stream.

Compare the original signed trajectory with the two-arrow run on Rust
at every step, summing up minus back. Check fresh poses to 1e-10 nm
and states, labels, associations and random streams exactly for each
pair of corresponding C++ and Rust runs. Require 240 of 240 two-arrow
agreements for the strict control. A separate match in this experiment
does not change the original comparison.
