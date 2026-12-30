# GROOVE v0.7.0 release verification

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0) · [Release notes](../../releases/v0.7.0.md) · [Download page text](github.md) · [Asset inventory](../studio07/handoff/inventory.tsv) · [System requirements](../studio07/handoff/requirements.tsv) · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/SHA256SUMS)

The seven archives and four wheels are the original files built from
[9a1c17c726b7d7aeab192ebf62292dd839124ef9](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9).
The [recorded manifest](../studio07/handoff/SHA256SUMS) accompanies them.
The annotated tag includes release guides, host checks and the
[acceptance record](../../NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md).
The desktop and MPI defaults are unchanged. No files were repacked
and the third-party Python wheel cache remains separate.

## Reading the release check

[PBS 379215](379215.log.txt) ran the [verification script](verify.pbs)
on gpu015 in zeke. The [scheduler receipt](receipts.txt) gives the final
status. The guide revision was [e55bcb5a41730d268026343eacb51779f18e2822](https://github.com/LifeWorks/GROOVE/commit/e55bcb5a41730d268026343eacb51779f18e2822).
`ARCHIVES` was the absolute path to `target/pbs/378876.bcm11/packages/`
under the Studio 0.7 worktree. The original job directory is
`target/pbs/379215.bcm11/`. The Git log copy abbreviates local path prefixes.

* The product and test sources matched the qualified build. The [record
  verifier](../studio07/reconcile.py) checked the frozen evidence and
  recalculated every artifact digest. All 12 download links in the GitHub
  text matched the eleven filenames and the manifest. Seven documentation
  pages referenced the matching tag and manifest.
* A fresh installation of the serial package ran the documented example.
  Continuing from step 3 to step 10 reproduced the uninterrupted checkpoint
  and all [11 observations](../studio07/delivery/table.csv).
* The published desktop instructions ran in Bash and Fish. Both checked
  the example input and displayed a 1250 × 810 OpenGL frame under Xvfb.
  The host's existing XKB Compose diagnostic is retained in the log.
  See [keyboard limitations](../studio07/exceptions.md) and [the full
  installed interaction](../studio07/delivery/desktop/).
* The Python source installer used only the Linux x86-64 wheel in a new
  CPython 3.12 environment. The isolated import returned `0.7.0`.

The [integrated comparison](../studio07/delivery/) covers the existing
scientific workflows and the two Open MPI versions. The [host results](../studio07/platforms/)
cover the other three base wheels and the Apple Silicon capacity limit.
These unchanged components retain the earlier acceptance evidence.
