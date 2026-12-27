# Reversible encounters with a two-site catalyst

[PBS 376160](376160.log.txt) ran both models to step 202, including a native cut at 139. [PBS 376161](376161.log.txt) repeated the splits with the release binary and ran the full upstream inputs on `5c96c1a6` with seed 20260810. All four targeted Rust tests and Clippy passed on both revisions.

## Physical check

Only one free A site changes in `K(k) + A(a~X) <-> K(k) + A(a~Y)`. The catalyst's other site can still bind a second K. Rate 50 controls the reverse encounter and rate 10 controls the forward encounter, giving equilibrium Y fraction 10/(10+50). The original 1.4 `bimol_state_change_rates/check.sh` accepts 0.1667 ± 0.04 from 2 ms. Both programs passed this unmodified gate. For the displaced model the upstream README uses the second half of the run. We use the same numerical tolerance there.

| Input | Steps in input | Frames evaluated | Equilibrated frames | Mean Y fraction |
|---|---:|---:|---:|---:|
| [C++ centered](cpp_rates.csv) | 100000 | 101 | 81 | 0.178025 |
| [Rust centered](rust_rates.csv) | 100000 | 101 | 81 | 0.172963 |
| [Rust displaced](displaced.csv) | 200000 | 401 | 201 | 0.177065 |

At every recorded time, X + Y = 200, free K(k) equals the catalyst population and free K(kd) plus twice the number of dimers equals that population. Both increases and decreases occurred. All printed coordinates were finite and both resumed Rust runs produced byte-identical final native snapshots. The displaced input puts an irreversible free change before the reversible contact. Its forward index is 1 and conjugate index is 0. [#609](https://github.com/LifeWorks/GROOVE/issues/609) tracks exchange of these indices separately.

The simultaneous throughput probe on n049 took 38.17 s for the centered C++ case and 126.90 s for Rust. The three simulations ran concurrently. This is evidence to investigate the assembly cost during the finite performance review. It is not an isolated timing comparison or a speed claim.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=5c96c1a6e36057b1e0dc1376d59b4ad639024cb6,CASE=facilitated,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acx && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376161.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/facilitated.py) writes individual commands, outputs and diagnostics under each job directory.
