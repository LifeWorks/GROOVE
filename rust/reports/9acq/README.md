# Whole-box bonded output with independent domains

PBS 376110 ran `049c9183` on two ranks. #590 adds one whole-system
JSON array per due step with `--nerdss-1.4 --distributed`. The existing
rank files remain available, with or without `--rank-output`. Every
owner serializes only its committed groups. Rank zero checks the member
IDs across senders and orders groups by their lowest ID. Coordinates
already use the simulation box. No rank adds another slab shift.
This follows the whole-box convention of the [1.4 gathered writer](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/io_mpi/write_gathered_restart.cpp).
Group order is stable across repartitioning. Independent random streams
do not imply equal future states across solvers.

| Check | Result |
|---|---|
| Point owners at steps 4, 8, 12, 16, 20, 24 | 0, 1, 2, 2, 1, 1 groups. At 16 both ranks contributed. Matched reciprocal partners, state-dependent radius, labels, rotations, order and whole-box positions from both trajectories. |
| Native point continuation after 8 | Four subsequent global arrays byte-identical. |
| Import of a serial point frame at step 4 | One populated group, byte-identical to the serial writer. |
| Rigid C++ origin at 5 | One three-bond ring. Whole-box array byte-identical to the serial Rust writer from the same archive. |
| Rigid continuation after step 6 | Step 8 and 10 files byte-identical. |
| Empty control | Rust and pinned upstream MPI each wrote empty arrays on steps 4, 8 and 10. |
| Historical mode | Both existing owner files only. |
| Unit checks | Ordered payload validation and four ordinary bonded writer tests passed. The separate Python fixture suite was excluded by its existing ignore flag. This driver independently decoded the output. |

The Python comparison checks every new global frame against the exact
multiset of its two owner arrays, including the short final segment.
The original [per-owner evidence](../9dn/README.md) remains valid.
Formatting and Clippy passed. JSON restart exchange is separate (#582).

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=049c9183847d6c250d3156c7b47717916c198530,CASE=groups,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acq && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376110.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/groups.py) writes individual commands, outputs and diagnostics under each job directory.
