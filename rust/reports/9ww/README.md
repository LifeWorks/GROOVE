# P11 decision on the mixed free-R measurement

This is a source and evidence review for [#208](https://github.com/LifeWorks/GROOVE/issues/208)
and W14. The existing archives fully cover the requested reconstruction.
No additional simulation, pooling of samples, change of seeds or change of
tolerance is needed. The original **27/28 failure stands**. The independent
**21/21 result** supports accepting free in-plane motion under feature
class B. Both remain mandatory records for the candidate.

## What the original experiment measured

The [registered protocol](../9fd/protocol.md) fixes the free starts at
x = −50 and 50 nm. They stay apart. Capture and forced placement of the
separate contact control do not enter the free observation. The single
particle R is planar with D = 0.778 nm²/µs, no rotation and two mobile
coordinates. Ten updates at 0.1 µs give a variance of 0.1556 nm² per
coordinate per update, a standard deviation of 0.3944616585 nm and a
two-dimensional mean squared displacement of 3.112 nm² after 1 µs.
Dividing by 3.112 gives expectation one. The normalized sum of two
independent squared standard normals divided by two has variance one.

- The original [translation rule](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/trajectory_functions/create_complex_propagation_vectors.cpp)
  and [serial Rust propagation](../../src/rigid.rs) use a draw for
  each nonzero diffusivity. [Rng::scale_normals](../../src/math.rs)
  multiplies each such normal by the square root of 2 D dt. No z draw
  is taken for R. The independent [replay](../9fd/measure.py)
  reproduces the serial MT initialization, two random placements before
  overlay and polar rejection. The soluble A consumes an extra initial
  coordinate, four orientation draws and three translation normals per
  step instead of two. R follows A in the serial stream. There were
  four initial retries across the flat seeds and none on the mixed runs.
- [Dynamics::diffuse and Stream::displacement](../../src/distributed/space/dynamics.rs)
  initialize motion by seed, step, physical group ID, retry and channel 2.
  There are no retries on this free path. The distributed R stream has
  the same draws for both layouts of A. Only a planar *bound group*
  uses rounded drag. R alone retains its template diffusivity.
  The replay independently rebuilds the keyed uniforms, polar draws and
  coordinates, checks separation at each update, and compares every
  original free statistic to the recorded output at 1e−10.
- PBS 317893 [reconstructed](../9fd/motion.tsv) all 65,536 statistics
  from 8,192 seeds, two models, two methods and two particles.
  The maximum mixed R errors are 2.6645e−15 serial and 1.6875e−14
  distributed. PBS 317896 checked the archives and reconstruction again.
  A misplaced draw or wrong scale would change this per-seed comparison.

## Evidence and decision

| Quantity | Original 317883 | Independent 317899 |
|---|---:|---:|
| Seeds | 20001–28192 | 100001–165536 |
| Serial normalized mean | 1.018741551 | 0.998029076 |
| Distributed normalized mean | 0.983207675 | 0.999514662 |
| Paired difference | −0.035533877 | 0.001485586 |
| Registered interval | [−0.084770368, 0.013702615] | [−0.015609208, 0.018580379] |
| Fixed paired margin | ±0.08 | ±0.08 |
| Decision | [27/28](../9fd/intervals.tsv) | [21/21](../9ff/intervals.tsv) |

The first interval goes 0.004770368 below its allowed limit. Its
half-width divided by 3.15 gives a paired standard error of 0.015631,
close to the independent-stream scale √(2/8192) = 0.015625. The observed
difference is about 2.27 standard errors. This comparison of scales
does not assume independence for the decision. The registered paired
analysis already uses the measured variance. Both original one-sample
residual intervals lie within ±0.08. Inclusion of zero in the paired
interval alone would not establish equivalence.

The [separately registered diagnostic](../9ff/protocol.md) retains all
65,536 seeds. Its narrower paired interval lies wholly within the
unchanged margin. Axis means, second moments and cross-axis products
also pass. The paired lag interval [−0.007160742, 0.016983996] lies
within ±0.04. PBS 317905 verified the compressed data and original failure.
The independent measurements agree exactly between one, two and four
ranks, including a four-owner restart on a different grid after step five.
The original 1×1, 2×2 and 4×1 runs likewise agree. The
[9ua table hashes](../9ua/tables.tsv) from 362887 and 362899 match
the [original hashes](../9fd/tables.sha256) and the independent
[raw observation digest](../9ff/check.py). The original exit remains 1.

Together these results support finite-sample variation between the two
streams as the explanation at the specified margins. They identify no
reproducible bias in the free displacement path. They cannot establish
that all seeds or other models behave identically. Reopen if a candidate
changes the per-seed reconstruction, layout identity, restart or
independent decision. The original test continues to report its own
result even when all explanatory evidence agrees.

## Earlier attempts

[317870 and 317873](../9fd/attempts.tsv) stopped during the separate
contact controls. [#206](https://github.com/LifeWorks/GROOVE/issues/206)
uses the existing contact tolerance only for supplied coordinates, with
a 0.001 nm overlap still rejected. [#207](https://github.com/LifeWorks/GROOVE/issues/207)
uses a certain live selection for a finite threshold above one while
prohibiting that encounter as a survivor. The first 66 mixed seeds
and all flat measurements were preserved. [The original review](../9fd/README.md)
retains 317884, the repaired regression, and [37 prior control intervals](../9fd/controls.tsv).
Neither correction changes the free trajectories in this decision.
