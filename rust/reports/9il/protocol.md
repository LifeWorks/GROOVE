# Two rigid regions with orientation-independent clearance

This is a new experiment. Retain the [9ik](../9ik/protocol.md) failure
on seed 20196 in job 335304 and the 195 complete preceding observations
([#271](https://github.com/LifeWorks/GROOVE/issues/271)). None of its
measurements contribute here. Count all 8,192 *initializations* with
the previous coordinates separately to establish the size of the
fixture error. Keep every invalid seed in that count.

Freeze the new A, B, C centers at (0,0,0), (0,10,0) and (6,8,0) nm
before applying the same two translations. Both reactive pairs start
10 nm apart. Each template lever is shorter than 4.33 nm and sigma
is 1 nm. The minimum possible initial reactive distance therefore
exceeds 1.34 nm irrespective of the sampled rotations. Compare each
displacement to these new starting centers.

All other [conditions and 13 decisions](../9ik/protocol.md) apply
unchanged, including the complete original set of seeds 20001–28192,
ten time steps, three layouts and restart, exact paired measurements,
physical rates, occupancy and displacement margins, and multiplicity
factor. Any failed seed still prevents acceptance.
