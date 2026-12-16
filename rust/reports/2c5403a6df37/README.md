# Rust verification report for 2c5403a6df37

Tested on 2026-12-16 on x86_64 Linux using Rust 1.100.0. The solver and
packages come from Git commit `2c5403a6df37f002ed8d620d03c7577d8ee16f1f`.
The C++ reference is `8159fc9`. These are experimental local builds.
The evidence supports short runs of the listed cases. It does not
establish production equivalence across the original schedules.

## What passed

All job numbers below use the PBS suffix `.bcm11`. The
[verification log](evidence.txt) records job 313218's comparison of
source files, fixtures, scripts and archives with the candidate. The
population and upgrade checks are separate jobs.

| PBS job | Check | Outcome |
| --- | --- | --- |
| 313213 | Offline release tests from Git archive | 464 passed, zero failures or ignored tests |
| 313208 | MPI integration | Passed including rank output, changes of rank count and mixed planar and bulk motion |
| 313210 | [Primary inventory](validation.tsv) | All 23 passed at original populations through step 10. Serial and four ranks agreed. A two-rank checkpoint at step 3 resumed in both modes. |
| 313211 | [Secondary inventory](other.tsv) | 66 of 68 ran through step 1 or 2, including 55 direct loads, five additions and six explicit choices |
| 313209 | Serial checkpoint exchange | 38 cases, 380 imports and 114 pairs of C++ continuations |
| 313212 | Planar comparison | 200 updates, 20 matching random states, native restart at 94 and C++ imports at 90, 95 and 100 |
| 313214, 313215 | [Serial and MPI archives](archives.sha256) | Extracted executables, data reader, documentation and source checksums verified |
| 313216 | [Four seeds per primary input](continuation.tsv) | 92 runs through step 200. Splitting at 97 preserved counts, terminal coordinates and checkpoint bytes. The last column hashes the final native checkpoint. |
| 313217 | [Full source and removal schedule](population.tsv) | All 59,999 updates and 30,001 sampled rows matched after splitting at 30,000. The eight observations passed the analytical bounds. [Output hashes](population.sha256) cover the uninterrupted run. |
| 313219 | [Upgrade from d89c575](upgrades.tsv) | All 92 older step-97 checkpoints resumed with the new package through step 200. Both builds agreed on counts, coordinates and snapshot bytes. |

The full uninterrupted Rust run took 59.82 seconds with 4,608 KiB peak
RSS on n065 while the split run used a second core. In prior tests the
unmodified serial C++ reference failed at update 133. Job 313217 used
a private build that skips retired slots in one loop. Its first 251 count
rows through step 500 agreed with Rust. This is the extent of the C++
comparison for that run. See the [diagnosis](../../TESTING.md#full-source-and-removal-schedule).

## Why two entries are blocked

In [other.tsv](other.tsv), read the result column even when the exit code
is zero. Checking the expected rejection succeeds for these two files.

- `sample_inputs/clathrin_pioneer/parmsMacroRate.inp` lacks a local
  `pip2.mol`. With the template from the macro subdirectory the release
  rates for one product disagree at line 184. The input in that subdirectory
  is a distinct model and passes separately.
- `sample_inputs/gagLatticeRemodeling/4-runRemodelingSim/newRates.inp`
  contains nine updates and no standalone model. Existing legacy restart
  files cannot be substituted for a compatible native base model.

## Reproduce or resume

Run these small checks from the checkout root on the original cluster.
The first check works without the PBS directories. The next two use the
original local packages. The files in this report preserve the digests
even if the job directories are removed.

```bash
report="$PWD/rust/reports/2c5403a6df37"
(cd "$report" && sha256sum --strict --check SHA256SUMS)
(cd target/pbs/313214.bcm11 && head -1 "$report/archives.sha256" | sha256sum --strict --check -)
(cd target/pbs/313215.bcm11 && tail -1 "$report/archives.sha256" | sha256sum --strict --check -)
```

For a new run use the [archive instructions](../../README.md#local-release-archives)
and [PBS validation procedures](../../TESTING.md#checking-a-committed-candidate).
The [compatibility guide](../../COMPATIBILITY.md) lists unsupported paths.
The [handoff](../../STATUS.md) records what to do next. Rebuilds can have
different archive hashes. Compare the source revision and test results.
