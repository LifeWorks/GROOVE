# Mixed fiber release from the last matching state

Repeat Rust on all 120 inputs of 316454 with the original neighbor
option. Reuse the exact saved C++ histories from that job. Preserve
the first printed coordinate, occupancy and random stream differences
separately. Measure every eligible free-pair distance in the two sets of
full-precision frames, including all 40 rapid-release starts. For each
of the 15 original divergent starts, resume the native checkpoint and
import the original C++ state and generator at the preceding step.
Keep the original and imported values even when a serial file cannot
be read. Compare bond identities, centers, and generator states
including the step following the original divergence.

Use the same threshold as 316456 for geometry, 2 nm times (1 − 1e−10).
Keep distances within 2e−9 nm of tangency in a separate column so that
a geometric discrepancy and a last-place shift are distinguishable.
A divergent count does not pass the cross-program check. Record the
results from the unmodified solver even if an additional experiment
explains them. Retain reproducible pre-divergence examples for #80.
