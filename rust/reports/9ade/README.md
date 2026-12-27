# Transition population and live-component accounting

The [1.4 regression](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/transition_matrix_totals/check.sh) enables tracking in rev_3D with two rows and columns for A and R. The solvers ran 20,000 declared steps, seed 20260810, 1,000 copies of each. Every component can contain at most one A and one R. Thus the sum of each matrix at any write must be a multiple of 1,000. Its final value must be exactly 1,000 times that template's last update step.

[376199](376199.log.txt) failed the divisibility check on [#622](https://github.com/LifeWorks/GROOVE/issues/622). The first nonzero Rust R matrix had 1,999,998 entries by weight. The final value was 19,986,863 at step 19,969 of the R clock, an excess of 17,863. The historical merge charged the departing right group twice. Both `record_point_changes` and `record_change` now pass the selected profile to `Transitions::record`. The optimized path includes the two participating groups and only other live groups when accruing stays. The historical mode retains the old comparison for earlier replays.

[376200](376200.log.txt) passed at `e22b618b`. The 11 frames, including the initial frame, are in the transcript in write order.

| Solver | Last updates A, R | Final sums A, R |
|---|---|---|
| NERDSS 1.4 | 0, 19931 | 0, 19931000 |
| Rust optimized | 0, 19969 | 0, 19969000 |

The association retains the A component. Its count of A remains one. Only the count of R changes in that component, so the A clock remains zero on this input. Each solver uses its own clock. The acceptance formula does not require identical event times.

[#621](https://github.com/LifeWorks/GROOVE/issues/621) adds the optimized template and creation diagnostics. Both binaries reported two population advisories without resizing the tables. The separate existing parent-creation example reported the created B but not its parent A in the optimized mode. The earlier profile remained unchanged. Three focused transition, parent and addition tests and Clippy passed.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=e22b618b42034838f343afe83f93387649f7e5e4,CASE=transitions,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9ade && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376200.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/transitions.py) writes individual commands, outputs and diagnostics under each job directory.

[Direct readback](review.tsv) preserves all 11 totals, both last-update clocks and the SHA-256 digests of the original matrix and restart files for both attempts.
