# GROOVE 0.7.0 release files

[Download v0.7.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0) · [Release notes](../../../releases/v0.7.0.md) · [Published SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/SHA256SUMS)

[Inventory and sizes](inventory.tsv) · [SHA256SUMS](SHA256SUMS) · [Requirements, licenses, jobs and instructions](requirements.tsv) · [Installed desktop](../delivery/desktop/) · [Release checklist](../../../NATIVE_STUDIO_RELEASE_CHECKLIST.md)

The GitHub release contains **11 files plus the manifest**. Those files
total 136,557,730 bytes excluding the manifest. All are the original
verified builds. The maintainer's copy remains in the following private
Kodiak folder.

```text
/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio07/target/pbs/378876.bcm11/packages/
```

All payloads correspond to [9a1c17c726b7d7aeab192ebf62292dd839124ef9](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9).
The SHA-256 of the `SHA256SUMS` file itself is
`0ec87238ee625f3fe895f01e1edb4e8d740b262578a09362447c9ec28dc40978`. Keep the names and contents unchanged.
The private package directory has exactly the listed files and the
manifest. The repository stores the inventory and supporting records.

| Choose | Included verification |
|---|---|
| [Desktop](../../../../docs/studio-installation.md) | `groove-studio-0.7.0-9a1c17c726b7-linux-x86_64.tar.gz`. Local solver, data reader, illustrated instructions, example and notices. [Actual window operations](../delivery/desktop/screens/) on Linux x86-64 with X11 and OpenGL. |
| [Serial](../../../../docs/getting-started.md) | The `x86_64-unknown-linux-gnu.tar.gz` archive, usable without a display, interpreter or MPI. Optional study scripts have separate requirements. |
| [MPI](../../../../docs/kodiak.md) | Archives ending in `-ompi4.tar.gz` and `-ompi5.tar.gz`. Use matching Open MPI libraries. [Both backends](../../../NATIVE_STUDIO_REGRESSION_REPORT.md) ran with both MPI versions. |
| Offline rebuilding | `groove-studio-source-` and `groove-parallel-` contain the locked dependencies. The [desktop rebuild](../jobs/378837.log.txt) and [parallel rebuild](../jobs/378841.log.txt) ran independently. |
| [Python](../../../../docs/python-installation.md) | `groove-python-` contains source and installer. Select one of four ABI3 wheels by the [actual platform](../../../NATIVE_STUDIO_PLATFORM_MATRIX.md). Additional profiles need matching dependencies. |

[The collection job 378876](../jobs/378876.log.txt) required successful
records for local staging, installed clients, default and study
regressions. It checked the [eight local files](../delivery/artifacts.tsv)
and three downloaded wheels, verified host and interpreter checks,
copied each file and checked all bytes again. The optional screen probe
has its own outcome. Its result does not qualify a desktop distribution.

For the hosted wheels, `source` in [the collector output](inventory.tsv)
is the job ID from [the final workflow view](../platforms/attempt-2.json).
GitHub carried the three successful results forward under new IDs.
`original_job` in [the instructions](requirements.tsv) identifies the
executions in [the first attempt](../platforms/attempt-1.json) that
actually created and installed those files. Only the unassigned Apple
Silicon job was retried. Its [service notes](../platforms/) explain why
there is no file for that machine.
