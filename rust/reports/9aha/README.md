# GROOVE command and deployment checks

Use the [9d047caa4739 build](https://github.com/LifeWorks/GROOVE/commit/9d047caa4739c48b9f0135a1fbdb0d12a25dfd23) for [v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0). The [earlier build](../9agx/README.md) and its checksums are preserved separately. The [adapter decision](../../MPI_BACKEND_DECISION.md) changed after the measured study. The new MPI programs use rsmpi. In a clean Kodiak job with no selected wrapper the default is Open MPI 5.0.8. A loaded Open MPI 4 or an explicit `GROOVE_OPENMPI=4` is supported. Use a matched runtime and launcher for each binary.

## Release files

The [outer SHA256SUMS](SHA256SUMS) and [sizes in bytes](archive-sizes.tsv) identify the four archives. They are staged on Kodiak in `/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/9d047caa4739`. The [GitHub assets](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0) carry these same file names and digests.

| File | Bytes | PBS build | Contents |
|---|---:|---|---|
| `groove-9d047caa4739-x86_64-unknown-linux-gnu.tar.gz` | 7,724,279 | [377348](377348.log.txt) | `groove`, `nerdss-data` and serial compatibility link. No MPI runtime. |
| `groove-9d047caa4739-x86_64-unknown-linux-gnu-ompi4.tar.gz` | 23,642,119 | [377346](377346.log.txt) | Serial tools and both adapter pairs, verified with 4.1.8. |
| `groove-9d047caa4739-x86_64-unknown-linux-gnu-ompi5.tar.gz` | 23,641,904 | [377347](377347.log.txt) | Serial tools and both adapter pairs, verified with 5.0.8. |
| `groove-parallel-9d047caa4739.tar.gz` | 6,023,923 | [377344](377344.log.txt), [377345](377345.log.txt) | The same offline source and 44 vendored directories reproduced on n102 and gpu015. |

Both Open MPI archives ship `groove-mpi` and `groove-hybrid`, the two `-native` fallbacks and five links for previous names. The [command table](../../MPI_COMPATIBILITY.md#command-names) includes the separate local Rayon program. The analysis tool and Rust library imports keep their original names. See [installation](../../RSMPI_INSTALLATION.md) and [release instructions](../../releases/v0.4.0.md).

## Evidence

* [377336](../9agz/README.md) checked the twelve new and compatibility commands. [377343](377343.log.txt) built a fresh installation. [1,079 passed, 0 failed, 63 ignored](377343.tests.log.txt) includes one new CLI test. Every indexed test in [377309](../9agx/377309.tests.log.txt) retains its outcome. The previous command wrote the first segment. The new command resumed it. The final checksum and [joined counts](377343.counts.csv) agree with the previous candidate.
* The serial package reran the [planar](377348.planar.sha256), [sphere](377348.sphere.sha256) and [catalyst](377348.catalyst.sha256) cases, reproducing all 42 files from the fixed 377057 comparison. Both MPI packages matched the serial output, rank counts, histogram and merged CIF checks, accepted two-to-one rank restarts from each adapter into the other hybrid adapter and rejected the [wrong 5.x](377346.mismatch.txt) and [wrong 4.x](377347.mismatch.txt) runtimes. All binary packages passed the 1.4 continuation. [377347](377347.package.fish) ran the printed Fish command.
* [377341](377341.log.txt) verified both preloaded Open MPI versions, the [clean selection](377341.selection.txt), four-to-two rank continuation and the two-host hybrid job on n050 and n051. The two final checkpoints matched. [377342](377342.log.txt) ran the printed distributed guide on n049 and n048. Open MPI 4 used 8 ranks with OB1 and Open MPI 5 used 4 ranks with 2 workers and UCX. Across [33 outputs](377342.events.tsv), particle and dimer counts, associations and releases matched each other and the [earlier direct run](../9agx/377268.events.tsv).
* [377349](377349.log.txt), [377350](377350.log.txt) and [377351](377351.log.txt) built disconnected installs for Open MPI 4, Open MPI 5 and MPICH. All passed relocation, pure-to-hybrid Bash/Fish continuations and both contact paths. The [Open MPI 4](377349.install.tsv), [Open MPI 5](377350.install.tsv) and [MPICH](377351.install.tsv) records capture build costs on their own nodes. These are installation checks only. The [performance data](../9agv/README.md) remain unchanged.
* [377352](../9ahb/README.md) directly crossed the old and new serial archives. See [scheduling inputs](queue.tsv), [submission commands](scheduling/submissions.tsv), [six-queue selection](scheduling/decisions.tsv), [hosts](scheduling/hosts.tsv) and [11 completed jobs](receipts.tsv). Original per-job files remain under `target/pbs/<job>.bcm11/` in the development checkout. The [log manifest](logs.sha256) covers the retained text evidence.

## Readback

From the repository root, `python3 -B rust/reports/9aha/check.py` reads the recorded evidence. The [PBS readback](../../pbs/groove_receipt.pbs) includes `--archives DIR`, checks the command links, manifests, executables, build revisions and dependency locks and compares simulation code with the first verified build. See [the readback record](../9ahb/README.md).
