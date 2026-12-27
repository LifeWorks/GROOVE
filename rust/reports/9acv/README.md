# Official optimized input review

PBS 376141 completed an inventory at `a6f775b41bcfa6ca8eba8c0e3cf7fd3a47af7359`.
[The results](inventory.tsv) record each engine separately. The exit
code means the inventory finished. It does not certify Rust support.
The ten inputs come from
[the frozen optimized regression directory](https://github.com/JohnsonBiophysicsLab/NERDSS/tree/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression).
Use the original models with a one- or three-frame horizon for initial routing.
The two startup templates with placeholders use the values in the driver.
The reference ran all ten. Rust ran the sphere without an implicit lipid.
The other nine reached a shared diagnostic in `reaction.rs` for different
reasons.

| Issue | Code path and affected inputs | Required evidence |
|---|---|---|
| #604 | `input.rs` and `site_rules.rs` route six startup fixtures with a single displaced interface to the point engine | Load declared rigid sites, propagate with those offsets and restore without discarding a site |
| #605 | `placement.rs` uses a 2 nm margin and the first matching site against all partner sites. PRs 89–92 use actual radii, state and changed coordinates | Exercise per-pair, file-direction, initial-state, vicinity and relocation predicates. Stop with a diagnostic on impossible placement |
| #603 | `bimol_state_change` and `bimol_state_change_rates` require distinct site and state roles and a reversible facilitated change. PRs 83–85 select and account for the reverse direction | Match the original equilibrium criterion and counters. Exercise the displaced reproducer and continuation |
| #606 | `creation_placement_crowding` has two stationary point templates and an active birth process. PRs 41, 43 and 92 inspect reactive neighbors for a candidate | Verify stationary dynamics and actual birth distances on the original input, including native continuation |

The existing spherical path needs its scheduled review. No new spherical
parameter combinations are requested by this comparison. Use the same
reference executables and retain the failed Rust diagnostics.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=a6f775b41bcfa6ca8eba8c0e3cf7fd3a47af7359,CASE=scope,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acv && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376141.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/scope.py) writes individual commands, outputs and diagnostics under each job directory.
