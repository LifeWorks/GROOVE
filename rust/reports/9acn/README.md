# 1.4 output schedules, state histograms and reversible changes

## Scope

The [input increment](../9acm/README.md) precedes this change. Reference objects and executable digests are pinned by [9acl](../9acl/README.md). The 1.4 mode in this report adds the selected output semantics and parser support. The orientation and loop changes have separate evidence. Later changes to random draw order require a candidate recheck of the statistical result.

| PBS | Source | Result |
|---|---|---|
| [376092](376092.log.txt) | `aafe8a3d` | Schedule controls passed. The existing mixed point model stopped at step 10 (#593). The official reversible model failed Rust load (#594). |
| [376093](376093.log.txt) | `2e55a196` | Eight Rust tests passed. Python read the unrelated multi-site file at module load (#595). |
| [376094](376094.log.txt) | `85c152fe` | Eight targeted tests, direct and split runs, two workers and two domains passed, including both modes at every local step. |
| [376095](376095.log.txt) | `6761d55b` | 18 tests passed. One separately invoked serial JSON decoder was ignored by the default harness. CLI comparisons, Clippy and formatting passed. |
| [376096](376096.log.txt) | `98cf5fbf` | The full official input, implicit surface conventions and numbered archive controls passed. |

## Schedules and histograms

The [writer comparisons](../../tools/upstream_cases/outputs.py) use 11 declared steps. For the disabled schedule the two serial writers, deterministic workers and upstream rank tables had copy-number rows at steps 0 and 10, transition output only at 0, no trajectory, PDB or bonded-complex files and a final restart. The two independent Rust domains wrote counts at the same two endpoints, no poses and one final restart directory. For the enabled schedule both serial implementations wrote counts, transitions and PDB at 0, 3, 6, 9 and 10, trajectory at 0, 4, 8 and 10 and bonded snapshots at 4, 8 and 10. Archive export wrote a numbered checkpoint at 6 in both implementations. A disabled checkpoint did not create one. Rust stores these files within its selected output directory. C++ uses sibling PDB and RESTARTS directories. The upstream MPI case writes only the initial trajectory and has no unscheduled final CIF. Rust deterministic workers retain the complete serial timeline and final rank CIF.

The 25-frame state histograms of the original mixed point fixture agreed between serial and workers. Combining rank tables with `nerdss-data histogram` gave the same compositions. Two independently advancing ranks conserved eight members at every frame. The schedule-only change covered 18 frames, including the restart edge. With state labels enabled, the implicit contact fixture retained the same pool and link labels and 3,900 implicit members over eleven frames. The default remains by type. The positional archive has no field for this switch. JSON persistence is checked separately under #582.

## Two discoveries

[#593](https://github.com/LifeWorks/GROOVE/issues/593) arose when a free state change selected a new capture radius while retaining the previous survival weight. Both ordinary selection and batch preparation now start a new encounter across that boundary. Same-radius and direct rate update cases retain their existing checks. The original seed 123 completed and restored after each step. The separate module-level input dependency in [#595](https://github.com/LifeWorks/GROOVE/issues/595) was removed from the point-only runner.

[#594](https://github.com/LifeWorks/GROOVE/issues/594) adds the [official input](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/sample_inputs/VALIDATE_SUITE/unimol_state_change_reversible/uni_state_rev.inp). Use the documented bulk separation and displacement defaults when no explicit value selects the solver. Compile both directions of each free change from its declaration. A zero-rate, one-way tag change shifts the position of the reverse records. The short comparison found 200 A(ser~U,tag~U) and 200 B(thr~U) initially. With saturated forward and backward rates both implementations alternated both product counts as 0, 200, 0, 200, 0. The tag count stayed at zero. The split at 1 and the uninterrupted Rust output had the same final native snapshot.

The [full comparison](../../tools/upstream_cases/chemistry.py) used the unedited input, SHA-256 `9ce9b26258a7de489c0e6951aa0a48f2c31fed1947db95a3cb7870921d3011a6`, seed 20260810 and 20,000 declared iterations. Follow the [upstream test](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/unimol_state_change_reversible/check.sh). It measures the mean product fraction after 0.001 seconds against 1000/(1000+3000), with absolute tolerance 0.06. Each series contributed 100 rows and kept tag in U.

| Executable | A(ser~P) | B(thr~P) |
|---|---:|---:|
| Rust | 0.24075 | 0.21950 |
| NERDSS 1.4 | 0.22915 | 0.26915 |

The criteria are population means and a separate exact direction test. Neither test establishes identity of stochastic trajectories. The [queue table](queue.tsv) also pins CASE=history at `85c152fe` and CASE=chemistry at `98cf5fbf`.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=6761d55bbf3702c4871aada204bf085a5ce316c1,CASE=outputs,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acn && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376095.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/outputs.py) writes individual commands, outputs and diagnostics under each job directory.
