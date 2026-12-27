# Two-dimensional Green functions and tiny release probabilities

[376234](376234.log.txt) used all [original key samples](../9adm/README.md) on `62370eb2`. All eight finite rate tables passed. The absorbing limit was rejected (#629). The implicit area check exposed a missing tail and an incorrect lower endpoint (#630). A third discrepancy, #631, came from a shared upstream release calculation.

## Absorbing boundary

[376237](376237.log.txt) on `915850ef` verified every original table key. At an infinite surface sink the Dirichlet boundary gives a zero density at the inner radius. The first row vanishes while the outgoing flux stays finite. The scaled first coefficient uses the limiting conductance, preserving the symmetric finite-volume solution without an arbitrary large rate. This is a mathematical boundary check of the kernel. The program continues to require supported finite rate declarations in input files.

| Original samples | Comparisons | Maximum absolute error | Bound |
|---|---:|---:|---:|
| Finite capture | 408 | 2.65e-9 | 1e-6 |
| Finite density | 2,048 | 2.70e-10 | 1e-6 |
| Absorbing density | 256 | 6.43e-12 | 1e-6 |

All sampled transposes were identical. At absorption every inner density value was zero and initial contact capture was one within 1e-9. The independent run used the same reference digests as 376234. Eleven ordinary kernel tests and Clippy passed. Three opt-in checks were excluded by the ordinary test command. The explicit table test ran separately. The implicit area repair is a separate gate.

## Upstream release cancellation

[functions_implicitlipid.cpp](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/reactions/functions_implicitlipid.cpp) computes a release as `1-exp(-x)`. The independent integrals in the upstream driver both use that same release. The [80-digit calculation](../../tools/upstream_cases/release_precision.py) uses the original physical parameters and decimal arithmetic. All [14 results](376237.release_precision.txt) include the absolute-step probability, selected area and discrepancy normalized by unblocked area. The only discrepancy above 1e-8 is the seventh key (index 6).

| Quantity | Pinned upstream | Independent decimal | Rust |
|---|---:|---:|---:|
| Release | 3.5659697417145253e-11 | 3.5659744681484777e-11 | 3.565974468148477e-11 |
| Interior capture area | 0.30950834373211222 | 0.30950875396294713 | 0.3095087539629471 |

Direct binary subtraction reproduced the original release exactly. The stable expression `-expm1(-x)` reproduced the independent result within 1e-25. Multiplication by 86.795 divided by 1e-8 amplifies that release difference. Keep the original raw discrepancy of 2.07307938e-7 of the unblocked area and [#631](https://github.com/LifeWorks/GROOVE/issues/631). The physical target stays at 1e-8. Check both integrals against their original references independently of release. No upstream file was changed.

Use [376230](../9adm/README.md) for the pinned reference job number below or rebuild that job and compare the two reference hashes.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=915850ef8d810f040f7663bcdaf5098fa9dd31de,CASE=planar_tables,SERIAL=376070,LEGACY=376072,MPI=376071,VALUES=376230 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adn && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376237.log.txt). Logs omit trailing whitespace. The [PBS driver](../../pbs/upstream_cases.pbs) runs the focused Rust checks from the recorded Git revision. The main assertion is in [the test source](../../src/plane.rs).
