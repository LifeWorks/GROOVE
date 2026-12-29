# Independent trajectory results

[Inputs](jobs.tsv) · [PBS records](receipts.tsv) · [Movie exercise](../../../python/tests/studio_movie.py) · [Exchange comparison](../../../python/tests/studio_exchange.py)

[PBS 378513](378513.log.txt) at d09f5c49 and [378515](378515.log.txt)
at 74623c5d used the [same recorded example](../../../tests/fixtures/sites/replay/)
and a fresh movie-only environment. The only third-party packages were
Pillow and imageio-ffmpeg. Six pre-existing XYZ tests passed. Both PDB
and XYZ returned the 15 expected centers across five iterations, including
the proper half-box translation for PDB only. The CLI GIF had five 200 ms
frames. The MP4 had three 360 × 240 frames at 5 fps after stride 2. PNG
output, occlusion and parallel ordering were also checked. The new display
uses an independent palette and layout. An explicit compatibility environment
keeps the original public renderer.

[First frame label](before.png) · [Corrected label](after.png) ·
[Standalone GIF](movie.gif) · [XYZ video](movie.mp4)

Visual inspection of the initial successful output revealed a missing
micro sign [#680](https://github.com/LifeWorks/GROOVE/issues/680).
The fix uses ASCII `us` on the image. The calculated value stays in
microseconds. The regression compares the final image crop with an
independent drawing of `1.2 us`. Both original logs and images remain.

[378514](378514.log.txt) at 45237319 used an isolated [31-dependency
environment](exchange.txt) without the reference package. The old
interpreter ran only the independent control. The same input and title
produced equal complete decoded documents. Both actual files also matched
byte for byte in [the paired digests](exchange.sha256). All five frames
and 45 points are covered by the [existing absolute readback](../../io05/delivery/readback/pymedia.log.txt).
The general MDAnalysis warning about a synthetic label occurs on both
paths. Neither source data nor title was modified for the comparison.
Keep pandas 2 for simulariumio 1.13.0. Original solver inputs and
checkpoints are unchanged.
