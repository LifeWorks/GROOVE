# Several transfers during compartment binding

Extend the [six-body competition](../9cc/README.md). For entry or
exit place three centers on three distinct axes at radius 401 or 399.
The three on the destination side compete for one site. In a third
configuration put one candidate on each side with both rates enabled
and leave one reactive pair on each side. Use the original
orientations, random seed and 3-step split protocol. Seed-dependent
placements are calibrated on separated centers before reactions start.

Run the held and cycling bonds at distances 1.05 and 2.0 nm for
seeds 1, 17, 123, 832, 7, 11, 29 and 83. Keep all 96 starts and
all 11 frames. Require six bodies throughout and record the identities
changing sides, the population, radial violations and the bonds on
each side. Check simultaneous transfers, bidirectional exchange and
concurrent transfers and bonds. Compare the trajectories, counts and
RNG with the original 316507 program. Preserve strict results for each
direction and report the maximum difference of printed coordinates
separately. Compare all native continuations and both serial directions
at step 3.
