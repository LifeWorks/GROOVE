# GROOVE 0.5.0 candidate evidence

[Build 0e86fd99](https://github.com/LifeWorks/GROOVE/commit/0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a)
· [Artifact sizes and builders](artifacts.tsv) · [SHA256SUMS](SHA256SUMS)
· [PBS receipts](receipts.tsv) · [All job arguments and results](jobs.tsv)
· [Issue resolutions](issues.tsv) · [GitHub reconciliation](live-issues.txt)

The build revision is `0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a`.
The [first integration run](../initial/) passed the default solver suite
and found a feature compilation regression. The [targeted follow-up](../batch-api/)
records the four changed files and checks both APIs. All six candidate
files were regenerated at the corrected revision. The 0.4.1 release
remains the upgrade control. These same six files were selected for the [approved 0.5.0 release](../../../releases/v0.5.0.md).

## Installed results

| Job | Inputs, check and result |
|---|---|
| [378439](378439.log.txt) and [378440](378440.log.txt) | Open MPI 5.0.8 and 4.1.8. Each archive installed with matching tools. Both directions between direct and rsmpi adapters resumed from two ranks to one hybrid rank. Rank counts, histograms, CIF, deterministic replay and the 1.4 profile continuation passed. |
| [378441](378441.log.txt) | Extracted offline parallel source. Locked dependencies built standalone, Rayon, both MPI adapters and hybrid programs with Open MPI 5. The comparison directories matched. |
| [378442](378442.log.txt) | Standalone CPU package. Serial executables, local installation, 1.4 continuation and embedded guides passed. |
| [378443](378443.log.txt) | Locked Python source, Rust vendor and ABI wheel. Built offline with rustc 1.100.0 and CPython 3.12.8. Clean base and full installs, GPL text and isolated notebook passed. Five executed cells, two tables, one decoded figure and the expected missing-run exception. |
| [378445](378445.log.txt) | All five builders have the same revision and exit 0. Their own checksums, the six copies and the final manifest agreed. The files total 67,217,155 bytes. |
| [378446](378446.log.txt) | Isolated serial, upgrade from the 0.4.1 binary at d6493a2a, offline Python, installed documentation, 12 [independent checks](cases.tsv) and final checksum readback all passed. |
| [378447](378447.log.txt) | Isolated `groove-study` with Python 3.9.25. Six tests, three package installations and four split runs passed. Serial, Rayon with two workers, MPI 4 with two ranks and MPI 5 with two ranks and two workers each matched the continuous control. |

[GitHub Actions](https://github.com/LifeWorks/GROOVE/actions/runs/52493290605)
also passed on the exact build SHA. The [33 summaries](ci-final-tests.txt)
include two wrapper tests and a separate replay invocation as well as
the 31 default-suite summaries. They total 1,114 passed invocations, 0
failures and 63 ignored entries. Do not add the 1,111 default tests in
the [first PBS run](../initial/tests.txt) a second time. [The exact test names](default-suite.tsv) match all 63 ignored cases
by target and name to their [separate historical run](../../9aea/README.md).
The [CI record](ci-final.json) identifies the tested revision and time.

### Installation and restart

The [readback driver](../../../pbs/io05_accept.pbs) first restricted
PATH to an empty location. `groove doctor` found neither Python nor MPI.
The direct run used the package example, contact file and seed 123. The
old executable wrote step 3 and the candidate continued to step 10.
The uninterrupted and resumed checkpoint digest was
`1d36be8b4fad0b09dbd43aaf9f3417e41abbe1c09690d22e7bfd071987234ea4`.
The old reader, the new reader and the joined segments returned the same
[eleven observations](table.csv). No restart seed was supplied.

[Installation](readback/install.log.txt) and [guide execution](readback/guides.log.txt)
preceded [test-runner installation](readback/pytest-install.log.txt).
The test-specific logs preserve warnings and returned values.

| Installed workflow | Observations |
|---|---|
| [API](readback/pyapi.log.txt) and [data](readback/pyanalysis.log.txt) | Optional imports, 16 names, selection, dtypes, exact observations, sparse frames, histories, ensemble statistics, caches and plotted data. |
| [Editing](readback/pymodel.log.txt) and [external object model](readback/pyobjects.log.txt) | Typed inputs and independent readback, registries and their references, local geometry and validation results. The invalid center-only output stays diagnostic. |
| [Batch](readback/pybatch.log.txt) and [stop](readback/pystop.log.txt) | Explicit streams, direct controls, saved state, recorded failures, active and queued cancellation. |
| [Numerics](readback/pynumerical.log.txt) | Ordered equations, analytic and reference comparisons, fixed stochastic histories and zero-event behavior. |
| [Media](readback/pymedia.log.txt) | GIF, MP4 and both interchange encodings. Checked frame content, order, times and identities. |
| [Tk](readback/desktop-tk.log.txt) and [Qt](readback/desktop-qt.log.txt) | Interactive editing, explicit and independent streams, continuation, selection, plots, saved CSV, playback controls and application shutdown. |
| [OVITO](readback/ovito.log.txt) and [PyMOL](readback/pymol.log.txt) | Independent viewer environments with virtual displays. Each processed all five saved frames. |

## Evidence locations

The full [submission index](jobs.tsv) covers the 88 PBS submissions from
the tagged source audit through readback. It records 70 zero exits and
18 other results, including one job that never launched. Resolve the
last column relative to `rust/reports/io05`. `<checkout>` stands for
the development worktree. The job's input revision identifies the GROOVE
checkout. For the first inventory jobs the separately staged script is
identified by its own digest. The unedited logs, files and working trees
remain under `target/pbs/<job>.bcm11/`. Portable log copies abbreviate
machine paths, strip console formatting and omit repetitive installation
messages. No failure was replaced with a successful log.

| Earlier nonzero job | Disposition |
|---|---|
| [378348](../readers/) | Incomplete source export, #653. Corrected export passed 378349. |
| [378352](../analysis/) | Incorrect validation cadence, #656. Corrected comparison passed 378354. |
| [378357](../workspace/) | Upstream compact vector parsing, #657. Checked both formats and original behavior in 378359. |
| [378367](../cli/) | Help expectation for argument-free commands, #659. Passed 378370. |
| [378375](../numerical/) | Original repeat and initialization errors, #660–662. Controls in 378376 and corrected adapter in 378378. |
| [378379, 378381, 378382](../objects/) | Original JSON reload and incomplete input problems, #663–665. The original C++ control also could not simulate the incomplete deck. 378383 verified corrected reload and explicit diagnostics. |
| [378384, 378386, 378387, 378389](../visuals/) | Graphics initialization, lost toolchain path, missing encoder and Qt cursor library. 378385, 378388, 378390 and 378391 covered separate viewer and movie fixes, #666–668. |
| [378405, 378407, 378410](../schedules/) | Valid disabled histories, integer time columns and a held job on n045. #673–674 fixed. 378411 replaced the unstarted job. 378412 checked all 1,944 segments. |
| [378413](../timing/) | Comparison supplied different output names and hence different titles, #675. 378415 finished only the outstanding work. |
| [378420](../extras/) | Two independently installed extras lacked required dependencies, #676. 378422 exercised four clean installs. |
| [378435](../initial/) | Optional spatial and replica API collision, #677. 378436 and 378437 passed the affected paths before all packages were rebuilt. |

The six files are in `target/pbs/378445.bcm11/packages/` in the
development worktree. The SHA-256 of the [manifest](SHA256SUMS) is
`847ec18ae7d0cf4ec52022b43b5829186c293d9409a99e6816a32fee421e49c8`.
The 91 optional external wheels in `target/pbs/378443.bcm11/wheelhouse/`
are private local installation materials. Their [versions](private-dependencies.txt)
and [file identities](private-dependencies.sha256) are recorded for
reproducibility. The package set excludes these third-party binaries.
See the [installation guide](../../../../docs/python-installation.md)
for the separate viewer and display requirements.
