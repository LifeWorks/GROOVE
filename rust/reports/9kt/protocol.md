# Incoming checkpoints beside each crowded-track divergence

Take all 29 fresh first differences from the corrected [9kr
diagnosis](../9kr/check/first.tsv). Keep the solver at `0e94f674`.
Start one step before, exactly at and one step after each difference.
For all 87 cuts, restore the exact native state, compare every following
state to uninterrupted Rust, and import the C++ state with the matching
generator. Distinguish an incoming free conflict, a successful import
with an already divergent incoming state and a branch after import.

Use the original C++ starts again to build a self-contained replay
bundle. At the first difference record the IDs, distance at the preceding
step, C++ distance, Rust distance, incident bonds and cancellation
decision for each conflicting pair. Where both sides of a pair are newly
free, record both. Check the direct and imported generators, partner IDs
and full-precision centers from the preceding cut through the last frame.
Report maxima separately for differences above 2 × 10⁻⁹ nm. Verify all
printed XYZ and count series against the appropriate uninterrupted path.
Retain the 9kr strict result even when a preceding cut recovers exactly.
