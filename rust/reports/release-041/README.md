# GROOVE 0.4.1 release checks

[Release notes](../../releases/v0.4.1.md) · [SHA256SUMS](SHA256SUMS) · [Job arguments](jobs.tsv) · [Scheduler receipts](build-receipts.tsv)

All four packages use [d6493a2a1a0c](https://github.com/LifeWorks/GROOVE/commit/d6493a2a1a0cb7f150a77594b10125b3aa224341).
The tag also contains the download links and verification records.
[GitHub Actions](https://github.com/LifeWorks/GROOVE/actions/runs/52357932274)
passed on the build revision. The previous [workflow review](../workflow/README.md)
retains the original failed attempts, corrected tests and package guide checks.

| PBS job | Check | Result |
|---|---|---|
| [377753](377753.log.txt) | Serial package | Archive readback, example outputs, native restart, 1.4 and historical checkpoint exchange passed |
| [377754](377754.log.txt) | Open MPI 4.1.8 package | Both adapters, hybrid continuation, rank tables, histograms and CIF merge passed |
| [377755](377755.log.txt) | Open MPI 5.0.8 package | Same checks as Open MPI 4, including adapter and rank-count changes |
| [377756](377756.log.txt) | Offline parallel source | Locked build with an empty Cargo home. Serial, Rayon, rsmpi, direct and hybrid outputs agreed. Six study tests passed |
| [377757](377757.log.txt) | Current and historical commands | All [12 versions](377757.versions.tsv) and [12 output directories](377757.commands.tsv) matched their expected results |
| [377758](377758.log.txt) | Exported source and private installation | 1,082 tests passed, none failed, 63 ignored. Identical checkpoints with and without a split at step 17 |
| [377760](377760.log.txt) | Install all three CPU archives with `groove-study` | Six tests passed. Serial, two Rayon workers, two Open MPI 4 ranks and two Open MPI 5 ranks with two workers each matched the uninterrupted checkpoint and [counts](377760.counts.csv) |

For 377760, the bundled contact model used seed 123 and a serial checkpoint
at step 3. Every layout continued to step 10. The combined CSV matched
the [previous release reference](../workflow/377721.counts.csv). The
standalone Rayon command came from the offline source build. The MPI
archives provide the hybrid runners. There is no new performance claim.

## Reproduce

Check [current queue availability](../../TESTING.md#queue-selection) before
each submission. Work from a full checkout. Submit the scripts listed in
[jobs.tsv](jobs.tsv) under `rust/pbs/` with the indicated build revision.
Use `-o target/pbs-logs/` and create that directory first. For the workflow
test set `ARCHIVES` to the absolute directory containing the four archives
and `SHA256SUMS`. Set `RAYON_PREFIX` to the directory containing the
optional `bin/groove-rayon`, `bin/groove` and `bin/nerdss-data`.

The [release readback](verify.pbs) uses `REVISION` for the documentation
and evidence commit, `ARCHIVES` for the download directory and `PREVIOUS`
for a v0.4.0 CPU installation. It compares executable inputs with the
build revision, verifies the exact download links and runs the examples
from the Markdown pages. Original job directories remain on Kodiak.
The log copies here substitute placeholders for local workspace and home paths.
