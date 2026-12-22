# 9fk · Near-wall displacement, binding and orientation

PBS 317944 on `a87f866072ae95f2daa77f82bc0d22f01463e1b0` passed
**all 20 intervals** in the [protocol](protocol.md) frozen at
`7685ca2678a8039b53764636c31e58a9d0412136`. The three layouts agreed
on every seed, including restart on another grid. The 16,384 paired
seeds compare serial and distributed Rust inside a 40 nm sphere for
ten updates of 0.1 µs.

| Outcome | Serial | Distributed | Paired interval |
| --- | ---: | ---: | ---: |
| Free A squared displacement / 120 nm² | 0.880040 | 0.885305 | [−0.019963, 0.030493] |
| Free R squared displacement / 120 nm² | 0.878135 | 0.881174 | [−0.022453, 0.028530] |
| Mean occupancy | 0.506128 | 0.506989 | [−0.013529, 0.015250] |
| Final occupancy | 0.456726 | 0.452576 | [−0.020909, 0.012608] |
| Uninterrupted occupancy | 0.229126 | 0.225342 | [−0.017841, 0.010273] |

[All outcomes](intervals.tsv) include radial gaps and three orientation
residuals. An uninterrupted dimer's expected x projection after nine
motion steps is exp(−0.36). Reflection translates both endpoints
together and preserves their direction. Near a wall the squared
displacement uses the unconstrained value only as a scale.

The [saved rows](sphere.tsv.gz) have the seed and two eleven-field
blocks, serial then distributed. Each block records normalized free
squared displacements for A and R, bound mask (first step in the
low bit), number of captures, normalized final midpoint displacement
squared, normalized gaps for free A, free R and the final midpoint,
and the final unit A-to-R bond vector. Unbound final dimer fields
are zero.

317951 on `d3d68b21a812af9aaae0cc481cd6b6b576b0af0d` independently
[reconstructed](measure.py) every distributed row from keyed draws.
The [summary](summary.tsv) includes 58,271 bounces in the far control.
Contact runs contributed 29,664 free bounces, 15,120 dimer bounces,
14,561 captures, 7,146 releases and 2,205 additional attempts.
Occupancy masks and capture counts agreed exactly. The largest
absolute difference across other fields was 2.18e−14.

317945 and 317946 repeated the [axial](../9fh/README.md) and
[planar](../9fd/README.md) samples with the same shared driver. Retain
the 28/28 and 27/28 decisions respectively. The latter job exited
1 under #208. See [reproduction commands](../../TESTING.md#distributed-spherical-points).

317952 on `cf468ccb69bd2a0f1cd5962ddfab5db89ca788a9` checked the
axial and spherical reports against the original files and confirmed
the separate 27/28 decision in the planar replay.
