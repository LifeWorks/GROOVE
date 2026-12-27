# Coordinates, molecule paths and decimal counts

PBS 376086 passed on capybara at `7e2a97696161a856a0864b22298b0e116e69a92c`. It includes #581 (`58e45b14`), #584 (`03598127`), #585 (`aeb80fba`) and two test driver corrections. Compare the 1.4 [coordinate reader](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/io/read_coordinate_file.cpp), [path resolver](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/parser/locate_mol_file.cpp) and [step parser](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/parser/parse_step_count.cpp). The original 0.1.0 baseline stays separate.

* Four library tests and three integration tests passed, including a nested directory, an ambiguous type, two explicit paths, an added type, missing and malformed files and a partial assignment. Integral exponents above 2^53 were parsed without taking any time steps.
* The 34 process checks include eight expected rejections. Both serial programs rejected a missing and an ambiguous template, a truncated XYZ file and a fractional nItr. All 23 file comparisons matched. Formatting and Clippy passed.
* The common two-particle input uses 11 steps as written, seed 123 and centers at ±5 nm. All 16 initial files were identical for fixed PDB, mixed-case XYZ, CSV and inferred CSV in Rust, Rust MPI, C++ and C++ MPI. Digest `e1faa114dd0f74cb101c4ed7bdd45ea053c7c3f5cd14f55468c4b8f315197ca4`. The populated trajectories and counts were compared within each implementation. The C++ MPI trajectory writer here produces the same initial frame on each rank, with no later trajectory frames. Its initial centers and separate count files are checked directly.
* Each input's Rust serial, two-rank and split-at-4 final snapshots matched. The explicit mapping changes the source fingerprint, so its snapshot is checked against the same mapped input. A one-center PDB and CSV also gave equal final snapshots.

## Earlier attempts

[376078](376078.log.txt) failed before executing tests because multiple filters went to Cargo. [#591](https://github.com/LifeWorks/GROOVE/issues/591) routes them to the test harness in `0b3afda6`. [376079](376079.log.txt) passed the seven tests and generated all initial files, then looked for a serial file in the 1.4 MPI output. [#592](https://github.com/LifeWorks/GROOVE/issues/592) checks both shards by name in `7e2a9769`. Neither early exit counts as a successful job.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=7e2a97696161a856a0864b22298b0e116e69a92c,CASE=inputs,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acm && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376086.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/inputs.py) writes individual commands, outputs and diagnostics under each job directory.
