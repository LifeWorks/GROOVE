# Qt automatic seeds and reproducibility

[#719](https://github.com/LifeWorks/GROOVE/issues/719) · [Original failure](../jobs/379271.studio.log.txt) · [Corrected test](../../../python/tests/pygui.py)

The Qt driver opened the shipped [replay model](../../../tests/fixtures/sites/replay/)
with fixed centers and seed 123, verified the expected result and exercised
the player. It then asked for fresh random seeds while still supplying the
same close centers. The first completed with seed 2153802008. The next
[receipt](original-run.json) has seed 4032960822 and a nonzero exit.
The [solver](original-output.txt) reported overlapping free sites. The
[0.7.0](solver-0.7.0.txt) and [0.8.0](solver-0.8.0.txt) executables
both reproduce this with the original deck, coordinates and seed.

The [test-only change](https://github.com/LifeWorks/GROOVE/commit/2e5bdaeee8398a691696cd754db54b2b15bbf08f)
retains the seed 123 comparisons and requires the exact observed rejection
and saved failed receipt. Each Qt profile must also start two independent
automatic runs with the solver's initial placement. The test replays each
recorded seed and compares all six files with the direct CLI output, including
the checkpoint, counts, transitions, histogram, observables and final PDB.
It does not retry seeds or change solver rules.

The original [program](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd)
remains the build for executables and wheels. The test ships in the
Python source archive, so [379273](../jobs/379273.log.txt) rebuilt that
archive. The [readback](../../../pbs/io05_accept.pbs) checks that the sole
Git difference is `rust/python/tests/pygui.py` and compares the packaged
test with the correcting Git object. Staging verifies the SHA-256 of
the installed archive and records its own source revision.

## Installed result

[PBS 379274](../jobs/379274.log.txt) reproduced the old and new CLI
rejections, then ran the [corrected package](python-source.tsv). All
[12 installed cases](cases.tsv) completed with zero exit status.

| Installation | Automatic seeds as recorded | Result |
|---|---|---|
| [Standalone desktop](../jobs/379274.studio.log.txt) · [window](desktop-player.png) | 4231948743 and 564151429 | Fixed failure preserved. Twelve files matched. |
| [Full Qt](../jobs/379274.desktop-qt.log.txt) · [window](full-player.png) | 505171783 and 3987359730 | Fixed failure preserved. Twelve files matched. |

In the [cross-check](../jobs/379274.crosscheck.log.txt) the original
fixed seed produced the same checkpoint, final PDB and three time series
in the installed Qt workflow, CLI and native continuation. The Rust
analysis results also matched the ten Python comparisons. The two
profiles used the same installed driver. All original logs remain
in their numbered PBS directories.
