# Implicit-lipid state and role inventory

[PBS 376172](376172.log.txt) ran an inventory on `9d4171f6`. Exit zero means that outcomes were collected. Four Rust input rejections were recorded. This is not an acceptance job.

| Issue | Source and reproduction | Required evidence |
|---|---|---|
| [#612](https://github.com/LifeWorks/GROOVE/issues/612) | PR 82/83, a reverse conversion begins with the product pool populated in a box or sphere. | Use the appropriate intrinsic rate, conserve all free lipids, preserve the mobile catalyst, verify the signed observable and continuation through a reverse step. |
| [#613](https://github.com/LifeWorks/GROOVE/issues/613) | PR 59, original sphere/cycle model with the lipid in the first reaction position. Only the upstream solver runs it. | Preserve the declared product, rate and site roles in both orders. Verify box and sphere geometry and exchange. |
| [#614](https://github.com/LifeWorks/GROOVE/issues/614) | PR 79/81/82, unmodified embedded input and five templates from `run_code_tests/lipid_lookup_check.cpp`. The original solver runs the model with three lipid states, four proteins and conditional channels. | Verify partner-state lookup, occupied and free auxiliary sites, missing rates and a reversible channel. Require active-state evidence in addition to the short original simulation. |
| [#615](https://github.com/LifeWorks/GROOVE/issues/615) | The optimized reference stops before both conversion-only controls because `src/system_setup/set_rMaxLimit.cpp` counts only binding rows when the forward list is nonempty. | Preserve the upstream failure and assess the Rust controls from their geometry, state counts and continuation. No change to the archived reference. |

The existing #514 test remains the one-way control. Source fixtures and transformations are in [lipid_models.py](../../tools/upstream_cases/lipid_models.py).

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=9d4171f6fdc524ba4e858e397f2605225a30a89b,CASE=lipid_scope,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9ada && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376172.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/lipid_scope.py) writes individual commands, outputs and diagnostics under each job directory.
