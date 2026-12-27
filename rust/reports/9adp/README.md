# Pilot comparison against NERDSS 1.4

> **Timing correction for [#635](https://github.com/LifeWorks/GROOVE/issues/635).** The timer used here could include a polling delay of up to 50 ms. Use [376277](../9adz/README.md) for performance decisions. The original observations and output checks are retained below.

PBS 376250 ran eight uninstrumented processes on CPU 0 of [n049](376250.hardware.txt). The [input and binary digests](376250.input-hashes.tsv) identify the shared files, the upstream 1.4 peer, GROOVE 0.1.0 at 375b942d and the development build 54e402c1 with `--nerdss-1.4`. All runs used release optimization, seed 20260810, the original physical parameters, ten output intervals and an initial frame. Restart, PDB, trajectory and checkpoint intervals were set to 1,000,000. The input iteration count includes step zero.

| Original model | Physical steps | 1.4 seconds | 0.1.0 seconds | Development seconds |
|---|---:|---:|---:|---:|
| rev_2D | 2,000 | 1.216 | 2.618 | 2.668 |
| gagsphere | 1,000 | 0.866 | 4.122 | 1.320 |
| bimol_state_change_rates | 12,000 | 4.620 | Unsupported (#603) | 15.337 |

Each cell is a single observation. Use it to choose where to profile. Reserve performance conclusions for the repeated candidate comparison. [All eight runs](376250.cpu.tsv) preserve the unmodified frame counts and digests, including different stochastic outcomes. Solver agreement on equilibria and numerical kernels has separate [catalyst](../9acx/README.md), [planar](../9adn/README.md) and [surface](../9ado/README.md) evidence.

## Driver correction

[376243](376243.log.txt) stopped on the [12 raw rows](376243.counts.csv) from the peer. The peer writes an extra closing row when the last iteration is a scheduled sample. [#632](https://github.com/LifeWorks/GROOVE/issues/632) fixed the assumption of exactly 11 physical rows. The driver permits the twelfth row only from the peer and requires full row equality, including the time and each species. All rows are validated and retained. The [second run](376250.planar_cpp_1.csv) reproduced the entire first file byte for byte. The sphere and catalyst peer runs also repeated their last rows. All Rust runs wrote 11 rows.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=54e402c125e6ea11ef579b867d6e775f1c50fd1a,CASE=cpu_review,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adp && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376250.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/cpu_review.py) writes individual commands, outputs and diagnostics under each job directory.
