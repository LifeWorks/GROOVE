# GROOVE Studio 0.6.0 · release files

[Download GROOVE 0.6.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0) · [Release notes](../../../releases/v0.6.0.md)

The public release uses the verified files below without repacking.
The local build directories and separate dependency cache remain private.

[Inventory](inventory.tsv) · [Requirements and license records](requirements.tsv) · [SHA256SUMS](SHA256SUMS) · [PBS 378663](378663.log.txt) · [Submission](jobs.tsv) · [Receipt](receipts.tsv)

The 11 files were built from
[7297914a8bfac894e67f688dfe9dbdd3e2a4751e](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e).
Use the serial archive for ordinary CPU simulation. Select the matching
Open MPI runtime for either parallel build. The separate parallel source
archive provides a locked offline rebuild including Rayon. Python support
uses one base wheel per supported architecture and the source archive
includes the installer. The optional native viewer and its own vendored
sources are separate. See the [installation guide](../../../../docs/getting-started.md)
and [Python profiles](../../../../docs/python-installation.md).

The complete local staging directory on Kodiak is

```text
~/workspace/BioJazz/GROOVE/target/worktrees/studio06/target/pbs/378663.bcm11/packages/
```

Keep the paired `inventory.tsv` in its parent directory. The included
`SHA256SUMS` has SHA-256
`2e16ed2b6e622ecd042f76b2931aaa81f7e03eb5455760b2a12157bb8088890f`.
The collector rechecked the files after copying them, then ran
`sha256sum -c --strict SHA256SUMS` in the final directory. The independent
[Linux checks](../delivery/) and [host installations](../platform-final/)
used these exact digests. No binary archive was added to the Git repository.

## Provenance

Join the inventory and requirements files on the filename. For a hosted
wheel, the inventory preserves the latest check ID returned by GitHub.
The requirements file gives the original execution ID and URL. Both
attempts have identical successful host start and completion timestamps.
Each build metadata file identifies the first attempt. Only the cancelled
macOS arm64 job was retried. The hosted workflow as a whole reported
failure. No Apple Silicon executable or wheel was built, staged or counted.
[The last service annotations](../platform-final/attempt-2.json) and
[the original cancellation](../platform-final/attempt-1.json) distinguish absent
capacity from a failed assertion.

The Linux Python dependency cache stays in the private build area
`target/pbs/378597.bcm11/wheelhouse`. The source package records filenames
and hashes. Users supply their own matching third-party wheels, system
graphics libraries and MPI runtimes. The CPU bundles include the GPL text.
The viewer binary also carries notices for its 147 dependencies and fonts.
No automatic publishing step is part of the [collector](../../../tools/studio_candidates.py).
