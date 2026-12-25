# Soluble spherical association near another body or the wall

Use [9jj](../9jj/README.md), seed 17, 25 nm sphere. Run the two new
tests before changing the solver, then repeat after each correction.
In the A-source case (#296) at step 5 require a system rejection,
C2–A0 and B1–A8. In the B-source case (#297) at step 7 require
A0–B14 and no span rejection. Both histories must release on the
next update. Restore at steps 4 and 6, and reimport the same step
from RX1. Preserve the original tables and all other controls.

Compare 48 sphere and 48 box starts using the original driver.
Include the 12 eligible sphere controls and the 48 box controls.
Record any differences in fresh, native and both exchange directions.
Inspect both changed trajectories, rejection counters, event order,
geometry and generator history including all ten updates. Keep
the original serial and spatial single-template controls.
