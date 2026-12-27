# CPU performance after the Rust rewrite

PBS [375889](375889.log.txt) compared the original C++ revision
`8159fc90`, the Rust distribution candidate `1aae781f` and optimized Rust
`21ac3f8e` on n049, AMD EPYC 7662, CPU 0. The [nine input files](inputs.sha256)
match [the original acceptance manifest](../9abm/manifest.sha256).
All three executables used one thread, seed 123 and the original output
schedule. GCC 11.5.0 used `-O3` and Rust 1.100.0 used release level 3.
After a warmup, each engine ran once in each position in three rotating
orders. The uninstrumented wall times include launch, initialization,
simulation, output and shutdown.

| Model | Steps | C++ median s | Previous Rust s | Current Rust s | Rust time saved | C++ / current Rust |
|---|---:|---:|---:|---:|---:|---:|
| Free switches, 108 particles | 9,999 | 0.716402 | 0.264588 | 0.264577 | <0.01% | 2.708 |
| Point binding, 2,000 | 1,999 | 2.568088 | 2.868619 | 2.267740 | 20.95% | 1.132 |
| Rigid trimer, 300 | 999 | 3.368740 | 5.221066 | 3.719180 | 28.77% | 0.906 |

The current point run took 11.7% less time than C++. The rigid trimer
still took 10.4% more time. These are model- and hardware-specific results.
The [original release comparison](../9abm/README.md) used a different
processor. Its historical ratios remain separate.

[Timings](timings.tsv) · [summary and ranges](summary.tsv) · [hardware](hardware.txt)
· [binaries](binaries.sha256) · [all counts](output_rows.tsv) · [agreement](agreement.tsv)
· [files](files.tsv) · [receipts](receipts.tsv) · [queue and revisions](queue.tsv).

## Result checks

All 37 Rust output files matched byte for byte across both revisions and all
repetitions, including the native checkpoints. The driver checked species
conservation, times and coordinate counts separately for each engine.
The C++ comparisons reproduced the earlier results. Free and point counts
matched at 101/101 and 21/21 samples, with identical coordinates and
generator states. Default rigid trajectories matched counts at 2/11
samples. The [original neighbor ordering control](../9abl/README.md)
recovered all 1,000 count rows. The default search retains its broader
contact coverage as documented in [#2](https://github.com/LifeWorks/GROOVE/issues/2).

## Stage profiles and CUDA G0

The [temporary timing driver](../../pbs/cpu_stages.py) adds clocks only to
exported sources. Nested search times are included in the enclosing steps.
Individual phase samples inform where to work. The repeat measurements
above are the basis for the performance comparison.

| PBS | Revision | Observation |
|---|---|---|
| [375880](375880.tsv) | `1aae781f` | Searches were 49.4% of point steps and 31.6% of rigid steps. Rigid probabilities were 44.3%. The implicit surface model spent 81.7% in capture and motion. |
| [375883](375883.tsv) | `07bd9368` | Skip a grid cell if its nearest face exceeds the radius. Touching faces remain eligible. Point search took 0.764 s, previously 1.374 s. |
| [375885](375885.tsv) | `efbfcb57` | Filter incompatible reactant sites before computing distances. Bit collisions admit extra work and the original product lookup decides every hit. Rigid search took 0.669 s. |
| [375887](375887.tsv) | `21ac3f8e` | Retain the evaluated gap term locally and reuse prior probabilities only for an identical bulk kernel and a strict local result. Recompute transferred events and saturated selections. Rigid probability work took 1.770 s. |

[49 output files](profiles.tsv) matched the baseline at each step of the
optimization, including the surface profile. The first three jobs used
n045 and the last used n049, both EPYC 7662 nodes. The independent
[375888 test run](375888.txt) recorded 1,020 passes and 59 ignored tests.
It checks direct enumeration, exact cutoffs, role filtering and transfer
recomputation. [375890](375890.log.txt) verified the offline package and
identical serial, Rayon, MPI and hybrid output. The initial serial failure
and its fix are documented in [#577 evidence](template.md).

## Reproduce

Run `python3 -B rust/reports/9ach/check.py` to reconcile the archived results.
To repeat the comparison on PBS, select an available queue and use a Git
checkout containing the historical commits.

```bash
mkdir -p target/pbs-logs
rev=21ac3f8e681b2d2b976f1fed87c4f294b57a3277
driver=75cf6f7bbd5f8f2f4e076513b2398b1bb02c156d
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION="$rev",DRIVER="$driver" rust/pbs/cpu_compare.pbs
```

Use [the recorded variables](queue.tsv) for the individual diagnostic jobs.
No broad rerun or additional model combination is required.
