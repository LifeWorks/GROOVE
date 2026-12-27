# P11 · Explicit planar and mixed point ensembles

**27 of 28 intervals passed. The mixed free R comparison remains open
under [#208](https://github.com/LifeWorks/GROOVE/issues/208).**
The [protocol](protocol.md) was frozen at
`c596321f4398f043e91996d7599545d47e387a37`. Keep this outcome
in subsequent reviews. The [independent diagnostic](../9ff/protocol.md)
uses a separate sample.

The completed [flat](flat.tsv) and [mixed](combined.tsv) measurements
from PBS 317883 on `08c718736106346d1d86aca01cd5404bf439dcbd`
contain all 8,192 paired seeds per model. Each row lists the seed,
then five serial fields and five distributed fields in the same order.
They give normalized free displacements squared for A and R, occupation
bits with step one in the low bit, cumulative captures, and the final
in-plane midpoint displacement squared in nm² (zero if unbound).
The 1×1, 2×2 and 4×1 MPI layouts agree exactly, including restart
on a different grid at step five.

## Interpretation

All 14 flat and 13 mixed [intervals](intervals.tsv) passed. The
mixed free R normalized means are 1.018741551 serial and 0.983207675
distributed. Both one-sample comparisons to one pass. The paired
difference of −0.035533877 has interval [−0.084770368, 0.013702615]
against ±0.08. This leaves equivalence unestablished. The interval
also contains zero. All reaction, size and dimer diffusion comparisons
passed. In particular, the mixed final dimer probabilities were
0.64734 serial and 0.65222 distributed.

PBS 317893 used [an independent replay](measure.py) with the original
seeds, Python's MT19937 with GSL initialization for serial and separate
step and ID streams for distributed. All [65,536 free observations](motion.tsv)
agree within 1.69e−14. The distributed R measurements coincide across
models because the stream is independent of the mobility of A. The
serial stream advances differently when A has a third mobile coordinate
and an initial orientation. Four initial planar placements were retried
before loading the specified positions. This explains the two draw
sequences. The replay found no discrepancy in the applied diffusion
coefficients or the number of draws. It cannot prove the source of the
difference in sample means.

## Earlier attempts and corrections

All [attempts](attempts.tsv) used the original coordinates, seeds and
thresholds. All flat measurements match byte for byte across attempts.

- 317870 stopped at mixed seed 20001. Rounding a translated 1.2 by
  1.6 nm displacement put an exact 2 nm pair just below contact.
  [#206](https://github.com/LifeWorks/GROOVE/issues/206) at c5feb87
  applies the point conflict tolerance when both positions are supplied.
  Sampled placement retains its original comparison. A 0.001 nm shift
  of the x coordinate toward the partner still fails. 317874–317877
  passed 687 serial checks, 596 functional checks and both 9fc matrices.
- 317873 retained the [first 66 mixed rows](combined-prefix.tsv),
  identical to 317883, before stopping at seed 20067. On step eight the
  distance was 2.4736465969348123 nm, weight 4.498082280643518 and
  threshold 1.1859062237867308. The reference stores the product in
  [the 3D encounter routine](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/determine_3D_bimolecular_reaction_probability.cpp)
  and [compares a draw](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/determine_if_reaction_occurs.cpp)
  directly with that product. [#207](https://github.com/LifeWorks/GROOVE/issues/207)
  at 08c7187 selects the live contact with certainty if visited.
  No saturated encounter is retained for reweighting. Standalone
  probabilities and saved history still require valid probabilities.
- 317884 retained an old test expecting a finite threshold to abort.
  90f1c71 now tests the successful selection, draw consumption and
  retirement explicitly. A previous encounter with zero survival tests
  failure and unchanged state. 317885 passed 597 functional checks.
  317891 and 317892 passed 690 serial and 597 functional checks.
  The suites overlap.
- The earlier [37 interval controls](controls.tsv) at 317886–317888
  reproduce 9cl, 9dk and 9fb byte for byte. PBS 317896 replayed the
  archived comparisons, original outputs and independent reconstruction.
  Its success verifies that the failed interval is preserved. The
  [scientific decision](compare.py) continues to exit with status 1.

See the [replay instructions](../../TESTING.md#distributed-planar-and-mixed-point-pairs).
