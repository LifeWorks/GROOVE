# Candidate deployment checks

[Task revisions](queue.tsv) · [placement](scheduling/hosts.tsv) · [queue snapshots](scheduling/decisions.tsv) · [submissions](scheduling/submissions.tsv) · [PBS accounting](receipts.tsv). Raw builds, example outputs and logs are retained under `target/pbs/<job>.bcm11` in the performance checkout.

[Final receipt, PBS 377325](../9agy/README.md) confirmed every entry in the four archive manifests and the exact release binaries against the recorded evidence.

## Candidate inventory

The [source revision 8031d65bfe19](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b) passed [GitHub CI](https://github.com/LifeWorks/GROOVE/actions/runs/52252317997). All four files were built from that revision. [SHA256SUMS](SHA256SUMS) is the external manifest. [File lengths and full hashes](archive-sizes.tsv) include the earlier release and the incomplete serial job. Only files named by that external manifest are candidates.

| Archive contents | Bytes | Check at extraction |
|---|---:|---|
| Serial and data reader, Linux x86-64 | 7,695,842 | [377318](377318.log.txt) ran without MPI. The [planar](377318.planar.sha256), [sphere](377318.sphere.sha256) and [catalyst](377318.catalyst.sha256) inventories agree with all 42 retained 1.4 outputs. |
| Direct Open MPI 4 plus serial tools | 10,363,139 | [377312](377312.log.txt) tested 4.1.8 and [rejected 5](377312.mismatch.txt). |
| Direct Open MPI 5 plus serial tools | 10,363,219 | [377313](377313.log.txt) tested 5.0.8, [rejected 4](377313.mismatch.txt) and ran the [Fish example](377313.package.fish). |
| Offline parallel source | 6,020,455 | [377310](377310.log.txt) and [377311](377311.log.txt) produced byte-identical archives. Both rebuilt serial, Rayon, direct MPI and hybrid executables in fresh Cargo directories. Their output trees agreed. |

[377309](377309.log.txt) passed the clean export, formatting, Clippy, docs, installed simulation, split restart and [reader output](377309.counts.csv). The [test log](377309.tests.log.txt) contains 1,078 passes, zero failures and the same 63 ignored by the default command as in [377147](../9agq/377147.tests.log.txt). Three new tests cover post-release occupancy, indexed search and traffic counters. The two MPI packages passed replay, native continuation, C++ import, counts, histograms and CIF merging.

[377314](377314.log.txt) exited 1 after the ordinary 1.4 continuation passed. This linked checkout lacked the original PBS 377057 model directory required by `REPLAY_REPORT`. No serial archive from 377314 was promoted. The nine input hashes were checked against [377057](../9agj/377057.input-hashes.tsv), then `target/pbs/377057.bcm11` was linked to the retained directory in the original checkout. The same command and revision in 377318 passed. The retained pending archive from 377314 has the same SHA256 as the accepted 377318 archive. No code or expected file changed.

## Independent offline installations

The [deployment driver](../../pbs/rsmpi_deploy.pbs) verified the source archive and all internal digests, used a fresh Cargo home and target per adapter, and installed the two release binaries into private prefixes with four build workers. It recorded each pair once. These are installation observations. Compare **only within a row**. Native used two Cargo commands sharing its build directory. Portable used one with `--features hybrid --bins`. Open MPI 4 built native first. Open MPI 5 reversed that order.

| PBS job and host | MPI | Direct s / bytes | Portable s / bytes | Time change |
|---|---|---:|---:|---:|
| [377319, n051](377319.install.tsv) | Open MPI 4.1.8 | 38.59 / 14,117,248 | 41.34 / 14,163,424 | +7.14% |
| [377320, n098](377320.install.tsv) | Open MPI 5.0.8 | 30.11 / 14,118,744 | 33.54 / 14,164,840 | +11.39% |
| [377321, n048](377321.install.tsv) | MPICH 4.1.1 | — | 40.78 / 14,154,832 | — |

[4.1.8](377319.log.txt), [5.0.8](377320.log.txt) and [4.1.1](377321.log.txt) used Rust 1.100.0, Cargo offline mode, locked local dependencies and 44 vendored directories. The compressed source grew by 4,664,194 bytes (4.44× the [0.3.1 archive](../9agr/v0.3.1.txt) size). The full increase includes code and guides as well as the additional vendor tree. This is the total distribution cost. The optional adapter adds libclang to the build environment. The ten recorded runtime library lists resolve the correct MPI library and have no libclang dependency. Examples for the portable hybrid are [4](377319.nerdss-rs-rsmpi-hybrid.ldd.txt), [5](377320.nerdss-rs-rsmpi-hybrid.ldd.txt) and [MPICH](377321.nerdss-rs-rsmpi-hybrid.ldd.txt).

All three installations passed relocation and launched the copied executables. A two-rank Bash run stopped at step 4. The [Fish 4.9.3 continuation](377320.resume.fish) resumed with two workers per rank through step 10, matching the serial segments and continuous checkpoint. Both portable contact modes reproduced the serial output. The portable binaries were internal transfer tests. They are built from the offline source for a selected MPI stack and do not add public packages.

## Review commands

On Kodiak, run the following from the performance checkout. The first command reads [hashed records](logs.sha256). The [PBS receipt](../../pbs/perf_receipt.pbs) also checks every file of every archive using the second command. No rebuild or simulation is needed for either check.

```bash
python3 -B rust/reports/9agx/check.py
dist=/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/8031d65bfe19
python3 -B rust/reports/9agx/check.py --archives "$dist"
(cd "$dist" && sha256sum --strict --check SHA256SUMS)
```

For use and requirements see [installation](../../RSMPI_INSTALLATION.md), [the decision](../../MPI_BACKEND_DECISION.md) and [candidate notes](../../releases/v0.4.0.md). These artifacts are held locally pending approval.

## Published examples in the candidate guides

[377266](377266.log.txt) exited 2 before launching any solver. The second Git export resolved files relative to the extracted directory. [#646](https://github.com/LifeWorks/GROOVE/issues/646) tracks the [single-export correction](https://github.com/LifeWorks/GROOVE/commit/6c5255e3fc01e50ba10fed888170525214078fca).

[377268](377268.log.txt) passed on n045 and n046. The driver syntax-checked [all eight snippets](377268.examples.sha256) in the [tuning guide](../../MPI_TUNING_GUIDE.md) and [portable installation notes](../../RSMPI_INSTALLATION.md). It extracted and ran the printed two-host script with Open MPI 4 + OB1 on eight ranks and Open MPI 5 + UCX on four ranks with two workers per rank. The [summed event rows](377268.events.tsv) agree at all 33 timestamps. This checks the documented invocations. The [separate provider probes](../9agv/377230.transports.tsv) verify network selection for the timing matrix.
