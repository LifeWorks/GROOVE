# Where the three CPU workloads spend time

PBS 376251 added clocks to an exported copy of 6b20ef72. The input and core matched the [pilot](../9adp/README.md). All [42 files](376251.agreement.tsv), including three full native checkpoints, matched the uninstrumented development runs byte for byte. The [raw times](376251.profile.tsv) are inclusive. A nested search is also part of the phase calling it.

| Fraction of all steps | Planar | Sphere | Catalyst |
|---|---:|---:|---:|
| Candidate construction | 20.51% | 45.51% | 34.65% |
| Standalone probability pass | In selection | 15.86% | 32.71% |
| Selection and motion | 21.01% | 22.67% | 21.72% |
| Component rebuild | 25.41% | Included above | Included above |
| All nested spatial searches | 33.44% | 37.61% | 21.35% |

The point solver rebuilds a general graph for disjoint dimers. In a planar bin containing all sites it also queries empty layers. The bulk catalytic encounter can reuse the previous gap calculation when its length and contact radius are unchanged. Test these costs without changing formulas, candidate order or draws. Require the same 42 outputs for any local optimization. No phase clocks enter the production source. The [instrumentation](../../pbs/cpu_stages.py) runs inside PBS.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=6b20ef723ad417f958b7258f33b4976847e68d10,CASE=cpu_profile,SERIAL=376070,LEGACY=376072,MPI=376071,PILOT=376250 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adq && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376251.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/cpu_profile.py) writes individual commands, outputs and diagnostics under each job directory.
