# 0.2.0 candidate with the optimized 1.4 profile

**Accepted for the reviewed scope.** All [13 groups](376267.candidate.tsv) in PBS 376267 and the numerical controls in [376269](376269.log.txt) passed on [eccdb633](https://github.com/LifeWorks/GROOVE/commit/eccdb633ed0b7a7b124c8da425595e59d02984ee). The [first candidate](../9adt/README.md) failed two groups. Both [targeted reruns](../9adv/README.md) and the new combined run passed. The original input files, accuracy limits, equilibrium criteria and historical comparisons are unchanged.

The [development history](history.md) links all 34 earlier nonzero exits to their explanations and successful follow-up checks.

## Evidence

| Checks | Result on 376267 |
|---|---|
| Inputs and schedules | The four center encodings, molecule paths and integral step declarations round-trip. The eight expected rejections cover ambiguous, missing, short and fractional inputs in both readers. State histograms and period settings pass. |
| Archives | [33/33 imports](376267.imports.tsv) on eleven original models include the clathrin exclusion from #633. The invalid attached pose is the ninth expected rejection. [17/17 exchange checks](376267.exchange.tsv) include the gathered archive from this same job. The stateful lipid model preserved its active bound product and incoming streams. |
| Rank output and restart | Two ranks produced the registered tables. The step-500 cut and step-999 serial endpoint match. The upstream MPI stream tags and Rust gathered continuation pass. The distributed point and rigid frame checks include ownership, continuation and empty snapshots. |
| Deterministic execution | The [short example](../../README.md#try-the-14-profile) matched after a native split and read the standalone JSON. Serial, two-thread Rayon, two-rank MPI and hybrid matched on **all 14 files** of the same centered catalyst input. Both Rayon library tests passed. |
| Reversible changes | Rust fractions 0.25700 and 0.27335 and peer fractions 0.22915 and 0.26915 are within 0.25 ± 0.06. The spectator remains inactive. All 11 implicit histogram frames and all four JSON or positional schedule checks pass (#634). |
| Spherical trimer | Original 8,000-iteration input. Both solvers retain 900 points inside the sphere, all six conserved totals and three matching within-engine bond counts at all nine frames. Bond histories differ between engines. |
| Stationary birth | Both solvers retain 1,000 A and create 36,234 B. No A–B pair is closer than 5 nm. Continuous and split native results match. |
| Catalysts | The centered fractions are 0.172963 for Rust and 0.178025 for the peer (81 samples). Displaced Rust is 0.177065 (201 samples). All are within 1/6 ± 0.04. The original 100,000 and 200,000 iteration controls, both mass balances and both native replay checks pass. |

The tested scope is recorded in the [register](../../UPSTREAM_TRACKING.tsv).
Use [the compatibility guide](../../UPSTREAM_COMPATIBILITY.md) for differences in stochastic streams, archive support and output conventions. The exchange TSV quotes empty detail fields. The [binary digests](376267.binaries.sha256) also identify the serial solver in [both packaged distributions](../9adx/README.md).

## Numerical controls

[376269](376269.log.txt) explicitly selected both optional numerical tests and also ran eleven ordinary tests. All 2,712 planar table values are within 1e-6. The maximum error is 2.649e-9 rounded up. All 14 implicit integral and area keys are within 1e-8 using the independent release. The maximum scaled area error is 2.882e-9. The raw key-6 deviation of 2.0731e-7 from upstream is recorded in [#631](https://github.com/LifeWorks/GROOVE/issues/631). The [independent calculation](376269.release_precision.txt) is byte-identical to the [earlier check](../9adn/README.md) and gives a scaled error of 2.8052e-17 for that Rust area.

Run `python3 -B rust/reports/9adw/check.py` from the repository root to verify the committed evidence. For reruns fetch the [upstream graph](../../UPSTREAM.md) and prepare the [11 original archives](../9acr/README.md) and [two reference tables](../9adm/README.md). The combined job below uses the original archive job ID. For the numerical job use the second row of [queue.tsv](queue.tsv), changing the archive argument to `VALUES=376230` and the case to `planar_values`. Use the new fixture job IDs if rebuilt.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=eccdb633ed0b7a7b124c8da425595e59d02984ee,CASE=candidate,SERIAL=376070,LEGACY=376072,MPI=376071,ARCHIVES=376111 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adw && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376267.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/candidate.py) writes individual commands, outputs and diagnostics under each job directory.
