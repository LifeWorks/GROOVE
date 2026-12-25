# Resume the original-rate flat histories using reference rows

Preserve the 16 timeouts in [9fp](../9fp/README.md) under #222.
Use only the original 352 GSL rows for each completed rate and
the four available rows for k = 250,000. Never fill a gap from
the Rust simulation. In a temporary copy of 316507, populate
the two interpolation entries from the saved C++ grid, recording
every lookup. Require the same grid, input rates, step and mobility
as the [sampled control](../9hb/README.md). Return a distinct
status if either requested radius is missing. Keep parent and
return results separate.

For each seed, parent and edit order, first reproduce the original
matched-rate controls. Compare all 59 C++ files for each of those
16 cases, using the original generator comparison. Run all 16
unmodified input decks with the same reference adjustment. Compare
eight previously available parents to the archived outputs. Require
both types of step-1 parent to agree with the Rust trajectory through
the split. Check native staged, direct, split and RX1 paths plus
the C++ import followed by the four edits. Compare old Rust digests.
Try every step-3 return. Count missing requests separately from
physical disagreement. Subsequent integrations must preserve the
original serial quadrature and only use C++ reference inputs.
