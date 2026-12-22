# 9fh · Axial and axial–bulk ensembles

**28/28 intervals passed** on `10f305459ebdab0977e1b78cc8f70454b8bc6635`.
The [protocol](protocol.md) was frozen in
`0dd51ee281f85868f0f7b55865dfcb8438dd5e60` before sampling. PBS 317919
covered both inputs with seeds 30001 through 62768. All three layouts
produced identical rows for each model, including both trajectories
restarted after step five on a different grid.

[Axial](axial.tsv.gz) and [mixed](mixed.tsv.gz) data have one row per
seed and no header. Following the seed are five serial fields, then
five distributed fields. These are the normalized free squared
displacements for A and R, the bound mask with step one in the low bit,
the capture count and the final squared displacement of the bound
midpoint along x in nm², with zero when free.

| Model | Serial mean occupancy | Distributed mean occupancy | Serial final occupancy | Distributed final occupancy |
| --- | ---: | ---: | ---: | ---: |
| Axial | 0.554712 | 0.554251 | 0.527557 | 0.524292 |
| Mixed | 0.334937 | 0.337686 | 0.244720 | 0.249695 |

Read [all interval decisions](intervals.tsv) for free displacement,
binding kinetics, final size and uninterrupted-dimer movement. They
cover two isolated points over ten steps. The [track changes](../9fg/README.md)
and other competing reactions have separate directed checks.

## Failures retained

- 317914 on `1f6259bb1ac99a51ba84a8a7f0f1447aef4d613c` stopped at
  seed 30110. [#209](https://github.com/LifeWorks/GROOVE/issues/209)
  tracks the finite threshold 1.2938056438 at step ten. The live scan
  now accepts this contact with certainty when visited. The standalone
  API and survivor reconstruction retain their existing probability
  constraints. The [109 complete rows](prefix.tsv) agree byte-for-byte
  with 317919. All seeds and margins were retained.
- 317915 on the same version repeated the [plane samples](../9fd/README.md)
  with shared measurement code. Both complete samples and the 27/28
  decisions agree byte-for-byte. It exited 1 as expected under #208.
- 317932 on `cd04aa9921510547f0bdb3c32fb1c6a5bcf6b8a7` replayed the
  axial rows but the Python reconstruction missed the reflected radial
  tail for the mixed case. The first discrepancy was seed 30005.
  [#210](https://github.com/LifeWorks/GROOVE/issues/210) records the
  correction to [measure.py](measure.py). 317934 replayed both saved
  samples under `f5136e3c7fbb20e5d63f4a0c0922d5ec7294e299`. The
  [replay](summary.tsv) matches every distributed occupancy mask and
  capture count, including [43 certain axial captures](certain.tsv).
  Maximum absolute discrepancy across the displacement fields was
  1.137e−13.

## Regression coverage

317920 and 317922 passed 694 and 600 overlapping checks. 317923 reproduced
the 352 [9fg segments](../9fg/tracks.tsv). 317924 and 317926 passed
64 deterministic splits and 16 returns to serial across [soluble
partners](soluble.tsv) and [neighboring lines](lines.tsv).
317940 on `abf171f4d66e99b497d9f2b3975d37969cdc55bd` rebuilt the
intervals and independent trajectories, checked the archived records
against all layouts and verified the earlier plane outcome.
See the [replay commands](../../TESTING.md#p11-axial-and-axialbulk-pairs).
