# Original MPI options and the inclusive end of a run

The original [MPI main](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss_mpi.cpp) executes through `simItr <= nItr`. The [serial main](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss.cpp) stops at `simItr < nItr`. The new [model option](../../src/input.rs) changes only the horizon, including earlier edit stages. [The CLI](../../src/cli.rs) enables it with `--mpi-inclusive`. The value of `nItr`, periods derived from it, the default serial prefix and the checkpoint identity are unchanged. This does not enable the duplicate trials of [#389](../9ox/README.md).

## What ran

Both [PBS jobs](receipts.tsv) used solver `3ffdd160`. See [queue and versions](queue.tsv), [standalone output](372833.log.txt), [MPI log](372863.log.txt), [driver](../../pbs/mpi_entry.py) and [44 records and outputs](returns.zip).

* 372833. The [target](case.txt) and the [eight standalone tests](module.txt) passed. A declared 19 with automatic period still yields period 1. The default serial file matches the step 18 record of the inclusive run. A native continuation from that cut, a final native reopen, and standalone text reload succeed. The default endpoint and the upper limit remain enforced.
* 372863. Driver `89f258f4` checked the archived MPI executable against the hash in 348523. The [parser probe](../../pbs/mpi_entry.cpp) calls the original `8159fc9` command parser with the entry point's parameter initialization. The full unmodified executable was used for the fresh coordinate cases. The [9ou records](../9ou/README.md) supply the late cuts. No new historical restart was attempted.

## Findings

1. [#561](https://github.com/LifeWorks/GROOVE/issues/561). [Both owners](parser.tsv) pass parameter rank 0 to the command parser. The requested path `chosen.dat` becomes `restart.dat0` on each owner. This is a parser observation. Neither rank attempted to read that file. The actual writer uses `DATA/restart_R.dat` and `DATA/rng_state_R`. The rank RNG reader expects a staged `rng_state_R`.
2. [#562](https://github.com/LifeWorks/GROOVE/issues/562). The old parser captures both coordinate spellings. Fresh setup supplies an empty filename to the generator. At seed 123, moving the first center from −2 nm to 2 nm produced [identical iteration-zero CIF files](coordinates.tsv) containing 108 centers in the original executable. Rust MPI used the two requested x values. Serial and two-rank Rust trajectories, counts and checkpoints match in each case. Both clocks reach 1.2 × 10⁻⁶ s.
3. [#563](https://github.com/LifeWorks/GROOVE/issues/563). The [four histories](endpoint.tsv) start from steps 11 and 12 of both archived rates. At step 12 both imports reproduce the recorded counts, time and all 4,996 effective generator bytes. At step 11 the solver advances once and the stream changes. All starts conserve 108 particles. Serial and two-rank Rust returns match in counts, trajectory, final coordinates, RNG and native checkpoint. A three-rank resident restart at the terminal cut preserves the final row, coordinates, RNG and checkpoint. These are the previously missing 2 of 24 time origins in [9ov](../9ov/README.md). The original 22 results and [worker comparisons](../9oy/README.md) keep their scope.

Original C++ return samples remain unavailable under [#388](../9ou/README.md). This evidence covers complete single-owner records and fresh inputs. It does not combine historical partial-owner records, reproduce the two-pass state error, or infer a successful original return.

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
