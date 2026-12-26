# Final serial speed protocol

Use the same tested solver commit as [the final regression](../9va/protocol.md). Use the repository's original `8159fc90acb159941f596a2b47c04492925f24e6` executable sources for comparison. All work is confined to a single PBS allocation. Record solver and driver commits, host, CPU, available placement, compiler versions, GSL, source and executable digests. [The job](../../pbs/acceptance_speed.pbs) builds the serial targets with GCC `-O3` and Rust Cargo `--release` at optimization level 3. No fast-math options, architecture-specific tuning or parallel execution. Build slots do not count as solver threads. Every launch inherits the same one-CPU affinity.

## Fixed inputs

All paths below are relative to `sample_inputs/VALIDATE_SUITE`. The [driver](../../pbs/acceptance_speed.py) copies the original templates. Keep molecule counts, box, reaction definitions and dt unchanged. Use seed 123 throughout. Step zero is the initial state. Only the declared duration and output options change. Both programs receive the same model bytes. Require `timeWrite=100`, `trajWrite=500`, `restartWrite=1000000`, `checkPoint=10000000`, `pdbWrite=-1` and `RNGwrite=1`. The chosen final steps are outside the regular output cadence.

| Case | File | Particles | dt in μs | nItr | Advances |
|---|---|---|---:|---:|---:|
| Free translation with independent state switches | `unimolecular_reverse/uni_reverse.inp` | A 108 | 0.1 | 10,000 | 9,999 |
| Reversible 3D point binding | `bimolecular_reversible/rev_3D/parms3d.inp` | A 1,000 and R 1,000 | 0.1 | 2,000 | 1,999 |
| Multisite rigid assembly | `trimer/parm_hetTri.inp` | A 100, B 100 and C 100 | 0.3 | 1,000 | 999 |

## Timing and validation

1. In the isolated build trees add monotonic timestamps immediately before the first advance and after the last, before terminal output. Archive the exact timer diff. The loop duration includes intermediate scheduled output. Total process time includes startup, input, initial placement, the simulation and ordinary final output, including each program's native restart. Use default production solvers.
2. One warmup per binary per input (Rust then C++), followed by exactly three paired measurements in alternating order (C++ first, Rust first, C++ first). Preserve both intervals for each launch. Report min, median and max, and the ratio of C++ median to Rust median. Record failures separately. Only compare three completed repetitions with reproducible output within each engine.
3. Check all physical sample times, nonnegative counts, independent per-site conservation, initial and final atom counts and finite positions. Compare initial populations, all time series, coordinates by row and the 4,996 active generator bytes. Require exact free-case event counts, coordinates and RNG. Keep the exact sample agreement and maximum coordinate differences for both stochastic contact workloads. A single-seed speed observation cannot establish statistical equivalence. Retain mismatches for scientific review in light of the independent event and ensemble tests. No retries chosen for favorable timing.
4. P4, P6 and P11 have separate parallel comparisons. Additional tuning requires a concrete severe regression or an existing gate.
