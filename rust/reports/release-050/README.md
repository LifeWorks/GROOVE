# GROOVE 0.5.0 release checks

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.5.0) ·
[Release notes](../../releases/v0.5.0.md) · [Manifest](../io05/delivery/SHA256SUMS)
· [Build inventory](../io05/delivery/artifacts.tsv) · [Workflow assessment](../../IONERDSS_FINAL_ACCEPTANCE_REPORT.md)

GROOVE Studio is the name of the modeling, analysis and visualization
tools in GROOVE. Existing users keep the `groove` command, `import groove`
and the optional ioNERDSS 2.2.5 dependency. The release uses the six
artifacts from [0e86fd99](https://github.com/LifeWorks/GROOVE/commit/0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a)
without repacking. The tag includes the acceptance evidence and the
publication guides. The [original integration record](../io05/delivery/)
includes installation, upgrade, MPI, interactive and Python checks.

## Readback of the release instructions

[PBS 378503](378503.log.txt) exercised the
[publication guides](https://github.com/LifeWorks/GROOVE/commit/3ab96e18bd6bff1c5610616a822ee4b5b65e16d5)
on zeke after maintainer approval. This was a separate publication check
after the 88 integration submissions. It ran the [driver](verify.pbs)
with the [recorded arguments](jobs.tsv) and [finished successfully](receipts.tsv).

- All six files matched the original SHA256SUMS. The home page, getting
  started guide and release notes reference exactly these six filenames
  and the manifest.
- The Bash installation example extracted the serial archive into a fresh
  prefix. The README simulation, split restart and joined table matched
  the [accepted eleven observations](../io05/delivery/table.csv).
- The documented Open MPI 5 package installation and deterministic study
  reproduced that checkpoint and table. See [378439](../io05/delivery/378439.log.txt)
  and [378440](../io05/delivery/378440.log.txt) for the rsmpi and direct adapters,
  both Open MPI versions and hybrid execution.
- The Python source archive installer created a new environment with
  the release wheel, no index and no third-party wheel cache. The
  interpreter reported `groove.__version__` as `0.5.0`. The optional
  profiles have [their own installation checks](../io05/delivery/378446.log.txt).

For a repeat, point `ARCHIVES` at the absolute directory containing all
six files and `SHA256SUMS`. Use `REVISION` from the submission record and
the [queue selection guide](../../TESTING.md#queue-selection). Retain the
full job output in `target/pbs/<job>.bcm11`. The portable log abbreviates
paths to the checkout and home directory.
