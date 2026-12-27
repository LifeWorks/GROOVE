# Bounded CPU changes for the 1.4 workloads

> **Timing correction for [#635](https://github.com/LifeWorks/GROOVE/issues/635).** The timer used here could include a polling delay of up to 50 ms. Use [376277](../9adz/README.md) for performance decisions. The original observations and output checks are retained below.

The [phase profile](../9adq/README.md) identified unnecessary work in three routines. PBS 376254 compared 54e402c1 and b86786df with `--nerdss-1.4` on [n049](376254.hardware.txt), CPU 0. Both serial executables used Rust 1.100.0, release level 3, the [pilot inputs](../9adp/376250.input-hashes.tsv) and seed 20260810. Each row has one warmup and three timed runs per build. The order alternates. Elapsed time covers the driver invocation, including per-run input setup and output. See [all measurements](376254.cpu.tsv).

| Workload | Steps | Before, median s | After, median s | Change in elapsed time |
|---|---:|---:|---:|---:|
| rev_2D | 2,000 | 2.621633 | 1.971107 | −24.81% |
| gagsphere | 1,000 | 1.318041 | 1.318660 | +0.05% |
| bimol_state_change_rates | 12,000 | 15.288094 | 14.384945 | −5.91% |

Retain the point-dimer and single-layer changes and the term reuse. The sphere result shows no meaningful gain. These results compare the two Rust builds. The separate frozen candidate comparison includes the upstream solver.

* A one-site point graph has disjoint dimers. [Complexes::build](../../src/complex.rs) validates the edges and derives the components directly in ID order, while preserving association order for dissociation. Unsorted and general inputs retain the full traversal.
* [The spatial index](../../src/spatial.rs) skips two empty layers only when the complete visible population fits in one height cell. The actual three-dimensional distance and visitation order are unchanged.
* [PairKernel3D](../../src/pair.rs) reuses the previous scaled gap when radius and diffusion length are identical. Changing the intrinsic rate still uses the new reaction law and the prior survival. Imported records and changed geometric scales recompute the gap.

All [42 distinct files](376254.agreement.tsv) including native histories matched byte for byte across each workload's eight executions and the earlier pilot. The three new unit tests cover sparse IDs and graph order, different heights in one layer and exact rate, radius, mobility and transfer handling. All 108 targeted tests passed with four separate ignored ensemble tests. Clippy passed.

## Upstream decision

[PR 68](https://github.com/JohnsonBiophysicsLab/NERDSS/pull/68) factors the planar Green matrix across fixed quadrature nodes. [PR 76](https://github.com/JohnsonBiophysicsLab/NERDSS/pull/76) replaces the inner radial area calculation with endpoint terms. Rust already factors the inverse Laplace grid and caches the table in [plane.rs](../../src/plane.rs). Retain that implementation with the verified [absorbing limit](../9adn/README.md) and [annular currents](../9ado/README.md). The 2,712 values and 14 area keys are checked independently of timings. Upstream introduced an alternative error function at 61e75e58 and deprecated it at 4baa42f2. Retain Rust's existing scaled evaluation. The evidence supports the specific computations above. It does not establish a universal speed advantage or isolate a gain from replacing quadrature libraries.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=b86786df311fd1b322acfc8b385758bb02bb1860,CASE=cpu_compare,SERIAL=376070,LEGACY=376072,MPI=376071,BASE_REV=54e402c125e6ea11ef579b867d6e775f1c50fd1a rust/pbs/upstream_cases.pbs
(cd rust/reports/9adr && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376254.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/cpu_compare.py) writes individual commands, outputs and diagnostics under each job directory.
