# GROOVE 0.3.1 candidate acceptance

**Ready for the maintainer's release decision.** [Build 87ceb397](https://github.com/LifeWorks/GROOVE/commit/87ceb397f9e5754ccc2fbaf519a85d7d76ee469e) on `feature/openmpi5` passed [CI](https://github.com/LifeWorks/GROOVE/actions/runs/52229662167). The public tag remains [v0.3.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0). This record contains no 0.3.1 release or merge authorization.

The [job variables](queue.tsv), [six-queue decisions](scheduling/decisions.tsv), [assigned single hosts](scheduling/hosts.tsv), [receipts](receipts.tsv), [report checksums](logs.sha256) and [archive verification](verified.txt) cover the following runs. The example job used the exact guide and driver at [8fd8a646](https://github.com/LifeWorks/GROOVE/commit/8fd8a646817cb19163c4557d6b42aa79192208a6). The six other jobs used the same build revision.

| Job | What passed |
|---|---|
| [377143](377143.log.txt) | Both real modules auto-detected. Bash built the direct 5.0.8 runner and resumed on two ranks after four. The two-host MPI plus Rayon example finished with the same step-10 checkpoint. Both Fish blocks passed syntax checking. |
| [377147](377147.log.txt) | Clean exported checkout, formatting, Clippy, [1,075 tests](377147.tests.log.txt), documentation, offline installation, continuous and split execution and [joined counts](377147.counts.csv). All 63 tests marked ignored in 0.3.0 retain that status in the default suite. |
| [377148](377148.log.txt) | GNU/Linux x86-64 Open MPI 5.0.8 archive. [Wrong runtime rejected](377148.mismatch.txt). Fish 4.9.3 replay matched serial. |
| [377150](377150.log.txt) | GNU/Linux x86-64 Open MPI 4.1.8 archive. [Wrong runtime rejected](377150.mismatch.txt). Both MPI packages passed contact search, assembly, resident motion, native restart, C++ import, rank counts, histograms and CIF merge checks. |
| [377149](377149.log.txt) and [377151](377151.log.txt) | Identical offline source archive hashes. Each extracted copy rebuilt with an empty Cargo home under 4.1.8 or 5.0.8. Direct and hybrid test targets passed. Serial, Rayon, MPI and hybrid output directories agreed. |
| [377152](377152.log.txt) | The serial archive requires no MPI. All three binary distributions passed the 1.4 restart example. The serial archive reproduced the same 42 [planar](377152.planar.sha256), [sphere](377152.sphere.sha256) and [catalyst](377152.catalyst.sha256) outputs as the [0.3.0 release check](../9agk/README.md). |

## Archive inventory

The [outer manifest](SHA256SUMS) lists exactly four files. The installer and the serial executables in each binary archive had identical digests. Archive checks covered every regular file in the inner manifests, the build revision, crate versions and required MPI installation. Use the [deployment notes](../../releases/v0.3.1.md) to choose a package.

| File | Bytes | Files checked |
|---|---:|---:|
| `nerdss-rs-87ceb397f9e5-x86_64-unknown-linux-gnu.tar.gz` | 7,643,708 | 531 |
| `nerdss-rs-87ceb397f9e5-x86_64-unknown-linux-gnu-ompi4.tar.gz` | 10,291,702 | 534 |
| `nerdss-rs-87ceb397f9e5-x86_64-unknown-linux-gnu-ompi5.tar.gz` | 10,291,678 | 534 |
| `nerdss-parallel-87ceb397f9e5.tar.gz` | 1,356,261 | 462 |

From a checkout, run the following with `archives` pointing at the staged candidate directory on Kodiak. Omit `--archives` to verify the committed evidence without the local binaries.

```bash
archives=/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/87ceb397f9e5
python3 -B rust/reports/9agq/check.py --archives "$archives"
python3 -B rust/reports/9agn/check.py
python3 -B rust/reports/9ago/check.py
git diff --exit-code v0.3.0 87ceb397 -- rust/src rust/tests rust/rayon/src rust/hybrid/src sample_inputs
git diff --exit-code 9916c351 87ceb397 -- Cargo.toml Cargo.lock rust/Cargo.toml 'rust/**/Cargo.*' 'rust/**/*.rs'
git diff --exit-code 8fd8a646 87ceb397 -- rust/MPI_COMPATIBILITY.md rust/pbs/mpi_examples.pbs
```

The first comparison preserves the published solver and fixtures. The second ties the binary sources and locks to the actual [MPI builds](../9agm/README.md) used for [correctness](../9agn/README.md) and [performance](../9ago/README.md). The last checks the documented examples. Both MPI versions passed the requested scope. **Retain Open MPI 4.1.8 as the Kodiak default.** No timing from the [maggard exception](../9agp/README.md) enters the comparison. [#641](https://github.com/LifeWorks/GROOVE/issues/641) stays open for the native launcher on the affected host pair.
