# GROOVE v0.8.0 release verification

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0) · [Release notes](../../releases/v0.8.0.md) · [Download page text](github.md) · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/SHA256SUMS) · [Tested inventory](../studio08/delivery/inventory.tsv)

The release uses the files from [PBS 379282](../studio08/jobs/379282.log.txt)
with the [original manifest](../studio08/delivery/SHA256SUMS). The six
Rust archives and four Python wheels come from [82a8ae85d594](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd).
The seventh archive contains the Python source and installer from
[2e5bdaeee839](https://github.com/LifeWorks/GROOVE/commit/2e5bdaeee8398a691696cd754db54b2b15bbf08f). Only
[the Qt test](../studio08/qt/) differs between those two source revisions.
The [acceptance report](../../NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md)
explains the scientific comparisons, limits and platform coverage.
The archives have not been repacked.

## Verification before publication

[PBS 379440](379440.log.txt) ran [the release checks](verify.pbs)
on gpu015 in zeke with the [guide revision](https://github.com/LifeWorks/GROOVE/commit/cf34629d4675f5f6077db79c1a144c2be2d03afc).
The [scheduler receipt](receipts.txt) records the result.
The working directory was the Studio 0.8 checkout. `ARCHIVES` identified
`target/pbs/379282.bcm11/packages/` by its absolute path.
Original output is in `target/pbs/379440.bcm11/`. This copy of the log
abbreviates local path prefixes.

- Confirmed the source identities, eleven file names, sizes and SHA-256
  digests, twelve asset links on the download page and versioned links
  in seven guides. Both forms of the offline documentation passed their
  local link checks.
- Installed the serial archive in a fresh home. Resuming step 3 through
  step 10 reproduced the continuous checkpoint and all [11 count rows](../studio07/delivery/table.csv).
- Extracted the desktop to a new directory. Bash and Fish ran the documented
  model and OpenGL checks under Xvfb. The XKB Compose warning on the host
  remains in the transcript. Both shells displayed a 1250 × 810 window.
- Ran the [3D tutorial](../../../docs/studio-trajectory.md#optional-terminal-route)
  through a fresh native restart. XTest opened the trajectory in both shells,
  selected row 2 at 0.3 µs and reached the final frame. Both count tables and
  the PDB coordinates at steps 1 and 3 matched the [accepted data](../studio08/delivery/inputs/).
  [See the window during the check](replay.png).
- Verified the Python source archive and exact Qt test. A new CPython 3.12
  environment installed the Linux x86-64 wheel offline and returned `0.8.0`.

## Download verification

The manifest itself has SHA-256 `52bd31f6fc74ea4dae1f10a32061ac2e9b93e1e4c4e89ab3688f7f6264478b13`.
To check a downloaded set, keep its twelve files together in a new
directory and compare the manifest with the copy in the tagged source.
Run `sha256sum --check --strict SHA256SUMS` in that directory. On Kodiak
use an allocation. The `public` stage of [verify.pbs](verify.pbs) checks the
downloaded files against the tagged inventory and manifest. It uses the
existing installed tests for the same bytes.
