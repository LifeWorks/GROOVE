# Rust checkout after archiving the C++ engine

[1aae781f](https://github.com/LifeWorks/GROOVE/commit/1aae781f413aaafd7df0f3ccb1444148783f07bb)
removes 282 C++ engine files and four original build and development files.
The [tagged tree](../../../docs/legacy-cpp.md) contains the same bytes for all
286 files. The 16 C++ files remaining under `rust/tests` and `rust/pbs` serve
comparisons. The serial, MPI, Rayon and hybrid solver source directories
and their lockfiles match accepted solver `7a1c86ea`. The
[GitHub serial run](https://github.com/LifeWorks/GROOVE/actions/runs/52078379565)
passed with the updated checkout action.

| PBS job | Check | Result |
|---|---|---|
| [375853](375853.log.txt) | First isolated peer comparison at `dad5f28c` | Exit 1. The driver only requested generator output in the archived input. [#575](https://github.com/LifeWorks/GROOVE/issues/575) records the failure. |
| [375854](375854.log.txt) | [Shared pair input](../../pbs/legacy_smoke.pbs) at `a55d8856` | Exit 0. Seed 123, ten advances, all five tables and ten generator states agree using the existing [comparison rules](../../pbs/compare_short.py) for the duplicated C++ endpoint. |
| [375856](375856.log.txt) | [Export, offline install and native continuation](../../pbs/release_check.pbs) | Exit 0. An empty Cargo home, no active C++ engine, [1,016 passing tests and 59 ignored](tests.log.txt), docs and installed commands. Step 39 restart bytes agree with the run split at 17. [Joined counts](counts.csv) retain that cut. |
| [375859](375859.log.txt) | [Open MPI 4 binary distribution](../../pbs/package.pbs) | Exit 0. Unpack, checksums, native and C++ restarts, rigid, population, assembly, planar and distributed output checks passed. |
| [375860](375860.log.txt) | [Parallel offline source](../../pbs/thread_package.pbs) | Exit 0. Vendored build with a fresh Cargo home. The serial, Rayon, two-rank MPI and hybrid outputs match on the rigid example. |
| [375861](375861.log.txt) | [Historical MPI peer](../../pbs/legacy_peer.pbs) | Exit 0. [24 exchanges](peer.tsv) with 1–3 stock C++ peers and one Rust rank. |

[Issue #574](https://github.com/LifeWorks/GROOVE/issues/574) covered the stale
feature matrix generator. Job 375856 checked the original 278-file tree and
two bridge headers against archived commits, reproduced both TSV files and
the reviewed Markdown, and exercised source selection from the Rust-only
revision. Only these historical checks need access to the Git object store.

See [requests](queue.tsv), [allocation choices](scheduling/decisions.tsv),
[hosts](scheduling/hosts.tsv) and [accounting](receipts.tsv).
Run `python3 -B rust/reports/9ace/check.py` in a full clone with the tag.
This targeted distribution check supplements the [original acceptance](../../FINAL_ACCEPTANCE_REPORT.md).
