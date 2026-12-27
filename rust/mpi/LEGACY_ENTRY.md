# Original MPI entry points and equivalent commands

The baseline is `8159fc9`. This comparison covers the executable invoked by `make mpi`. See [the stage evidence](../FEATURE_PARITY_AUDIT.md) for scientific and distributed acceptance. The [MPI guide](README.md) lists the supported worker modes and the separate independent-stream domain implementation.

## A fresh simulation

The original [main](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss_mpi.cpp) obtains its owner from MPI, reads [command options](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_command.cpp), calls the [fresh input path](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input_for_a_new_simulation.cpp) and [prepares x partitions](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/mpi/prepare.cpp). It disables population-based unimolecular checks and the optional large-complex communication flag. The active loop still calls general reactions, measures candidates, handles two spatial parts, propagates and exchanges left and right neighborhoods. The [output step](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io_mpi/write_output.cpp) writes counts, histograms and scheduled CIFs, followed by [merging](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io_mpi/merge_outputs.cpp). A trajectory is initialized before the loop. Periodic trajectory and rank restart writes are disabled in that output routine.

| Original operation | Rust execution and evidence |
|---|---|
| `-f`, `-s` or `--seed`, coordinate override and diagnostics | [Shared CLI](../src/cli.rs), [fixed-column coordinates](../src/coordinates.rs), [MPI runner](src/main.rs). Specify a seed for replay. The old program accepted `-c` and `--coordinate` but generated positions with an empty filename ([#562](https://github.com/LifeWorks/GROOVE/issues/562)). Rust uses the supplied centers. Debug flags are for diagnostics. `-v` and `-vv` are accepted without changing the solver. |
| Initial frame 0, MPI terminal frame `nItr` | Use `--mpi-inclusive`. The serial default stops at `nItr - 1` on every runner. `--until` is an absolute, inclusive target within the selected range. Retain the flag on all legs that require the MPI endpoint. The original declaration and derived output periods stay intact ([#563](../reports/9abh/README.md)). |
| Site search, probability and motion, state, creation, loss and rate changes | Use deterministic MPI by default. [The shared step](../src/distributed.rs) preserves serial decisions. [Local workers](../src/distributed/local.rs) handle selected models. [9ua](../reports/9ua/outcomes.tsv) covers candidates and contests 362701/362724, edits 362749/363358, surface 363221, axial 363247, sphere 363249, rigid transfer 363298/363303, turnover 363433, population 363551/363568 and hybrid 363640. |
| Rank tables, frame ownership, merging | Use `--rank-output` and the [rank writer](../src/output/ranks.rs) for `DATA/copy_numbers_time_R.dat`, `DATA/histogram_complexes_time_R.dat` and `PDB/R_K.cif`. The global tables are already available. Use [counts, histogram and merge-cif](../DOWNSTREAM.md) for independent joins. Initial-only or empty legacy streams are not independent scientific observables. Do not use rank-local record order to join particles across frames. |
| Owner messages and distributed execution | [Legacy protocol](../reports/9lm/README.md) and [live peers](../reports/9co/README.md) test the wire records. [Distributed decisions](../reports/9wf/README.md) cover the opt-in mode. Use the documented model contracts. Ordinary deterministic MPI and `--distributed` have different random stream contracts. |

Inside a PBS allocation with the two executables built, the following uses the existing single-owner fixture on two ranks and reopens the final state on three. Separate launches need distinct output directories. The archive includes a model and its templates in each folder.

```bash
repo=$PWD
exe=$CARGO_TARGET_DIR/debug/nerdss-rs-mpi
work=$(mktemp -d "$repo/target/mpi-origin.XXXXXX")
unzip -q "$repo/rust/reports/9ou/rank_inputs.zip" -d "$work"
cd "$work/stock"
mpiexec -np 2 "$exe" -f model.inp --mpi-inclusive --rank-output \
    --import-cpp frame_11.dat --cpp-rng state_11.gsl --export-cpp --out two
mpiexec -np 3 "$exe" -f model.inp --mpi-inclusive --resident-motion \
    -r two/restart.rsdat --export-cpp --out three
cmp two/restart.rsdat three/restart.rsdat
```

## Which files can be resumed

1. **Complete historical one-owner record.** Explicitly name the record and its matching stream. `--import-cpp frame_12.dat --cpp-rng state_12.gsl --mpi-inclusive` opens the terminal cut with no advancement. The [observation build](../reports/9ou/README.md) saved 24 complete pairs. [348549](../reports/9ov/README.md) read steps 1–11 of each rate. [348614](../reports/9oy/README.md) verified 220 worker outputs and 88 further continuations. [372863](../reports/9abh/README.md) verified both remaining origins and advancement from 11 to 12. These are observations from a separate writer call. The original executable did not produce periodic rank checkpoints.
2. **Serial and deterministic native runs.** Use `-f INPUT -r DIR/restart.rsdat` with the matching model and ordered additions. Retain the same force, placement and neighbor options. The complete checkpoint contains the stream. See [serial exchange](../SERIAL_EXCHANGE.md) for `-a` and text imports.
3. **Distributed native runs.** Use the complete `restart-K/manifest` and every shard, with the matching input and a supported layout. See [the examples](README.md#distributed-checkpoints-output-and-load-balancing). [9wd](../reports/9wd/README.md) and [9wf](../reports/9wf/README.md) include ownership and layout changes.
4. **Incomplete rank exports or neighbor packets.** There is no validated transformation from an arbitrary set of historical partial records to a checkpoint. The original main writes `DATA/restart_R.dat` on an existing restart. The [state writer](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/math/rand_gsl.cpp) writes `DATA/rng_state_R` but reads `rng_state_R` from the working directory. The [parser](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_command.cpp) substitutes `restart.dat0` on both tested ranks ([#561](https://github.com/LifeWorks/GROOVE/issues/561)). The [restart routine](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_input_for_a_restart_simulation.cpp) receives the iteration by value ([#386](https://github.com/LifeWorks/GROOVE/issues/386)). Fresh partition setup is skipped on restart. Even the clock control produced no continuation samples at cuts 2, 5 and 9 ([#388](../reports/9ou/clock.tsv)). Keep the observed absence of a C++ return separate from successful Rust imports.

## Numerical interpretation

The old MPI run gives unreacted particles an additional free-state trial ([#389](../reports/9ox/README.md)). The two-pass observer reproduces 24/24 original steps. A one-pass comparison matches the serial counts, times and effective streams on all 22 shared steps. Rust uses the correct single trial. Comparing follow-on Rust histories to the old two-pass counts gives only 14/66 matching accelerated rows. This discrepancy remains recorded. Independent defects in population accounting ([#14](https://github.com/LifeWorks/GROOVE/issues/14)) and partial membership sends ([#78](https://github.com/LifeWorks/GROOVE/issues/78)) are not target behavior. Use conservation, reciprocal endpoints and the reference serial decisions to judge the deterministic run.
