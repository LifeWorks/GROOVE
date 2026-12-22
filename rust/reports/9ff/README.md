# P11 · Independent diagnostic of free R motion

PBS 317899 passed all 21 [registered intervals](intervals.tsv) on
`a88834bdd4f33490ac63ed714ca49ef720aa2202`. The earlier
[9fd result](../9fd/README.md) remains **27/28**. The diagnostic
provides separate evidence for [#208](https://github.com/LifeWorks/GROOVE/issues/208).
It does not replace the decision on the original sample.

The [protocol](protocol.md) was committed at
`9916e6e2858eb4910e807c048020af13c7881f9f` before sampling.
All 65,536 seeds from 100001 through 165536 are retained. One,
two and four ranks produced identical per-seed observations including
the changed-grid restart after step five. The [compressed table](metrics.tsv.gz)
contains the seed followed by the x and y coordinates at steps five
and ten for serial Rust and then for the distributed run. Positions
are in nm and use the box center as the origin.

The normalized mean squared displacements were 0.998029076 serial
and 0.999514662 distributed. The paired difference was 0.001485586
with interval [−0.015609208, 0.018580379] against ±0.08. The half-width
was 0.01710. The two consecutive displacement vectors had mean normalized
inner products of −0.00224 and 0.00268. Their paired interval was
[−0.00716, 0.01698] against ±0.04. All axis means, second moments
and cross-axis products met the prespecified criteria. No systematic
drift, anisotropy or lag correlation was identified at these margins.

PBS 317905 reran the analysis directly from the compressed archive,
compared all three originals and confirmed the failed interval in 9fd.
See [replay commands](../../TESTING.md#free-surface-displacement-diagnostic).
