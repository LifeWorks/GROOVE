# First 0.2.0 compatibility run

Revision ecbd357a passed 11 of the [13 named checks](376255.candidate.tsv) in PBS 376255. Its exit 1 is a real failure. The driver ran all independent checks to completion. [The same build's archive checks](../9ads/README.md) and [CPU run](../9adu/README.md) remain available. These results precede the [two corrections](../9adv/README.md).

| Group | Finding |
|---|---|
| [Imports](376255.imports.tsv) | 32/33 passed. Standalone versions of the compartment checkpoint succeeded. Its paired input failed at line 105 on an inactive center pair without explicit normals ([#633](https://github.com/LifeWorks/GROOVE/issues/633)). |
| Chemistry | Both engines passed the unmodified 20,000-iteration equilibrium test. The histogram control passed all 11 frames. The driver then required a positional file although JSON is the 1.4 default ([#634](https://github.com/LifeWorks/GROOVE/issues/634)). |
| Other 11 | Inputs, outputs, [17 exports](376255.exchange.tsv), stateful lipid exchange, rank tables, distributed snapshots, gathered restart, four deterministic solvers, original spherical trimer, stationary creation and the two catalyst models passed. |

The exchange table quotes empty detail cells to preserve the three-column TSV. The [full log](376255.log.txt) includes both failures and all later outcomes. [Binaries](376255.binaries.sha256) come from the same release build.

[376257](376257.log.txt) passed the [planar](../9adn/README.md) and [annular](../9ado/README.md) controls, including the [80-digit calculation](376257.release_precision.txt). Use the [recorded options](queue.tsv) with ARCHIVES pointing to the [model set](../9acr/README.md) and VALUES pointing to the [independent references](../9adm/README.md). The replay below repeats the numerical check. For the combined run change `CASE` to `candidate`, replace `VALUES=376230` with `ARCHIVES=376111` and retain the three peer IDs.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=ecbd357ad6b61b1ac404e331ff8ba61d06447f10,CASE=planar_values,SERIAL=376070,LEGACY=376072,MPI=376071,VALUES=376230 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adt && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376257.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/candidate.py) writes individual commands, outputs and diagnostics under each job directory.
