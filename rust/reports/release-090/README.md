# GROOVE v0.9.0 release verification

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0) · [Release notes](../../releases/v0.9.0.md) · [Download page text](github.md) · [Acceptance report](../../MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md)

The published programs come from [`1a198898c21f`](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab).
[PBS 379816](../studio09/jobs/379816.log.txt) assembled the exact files
from Kodiak and the [three assigned platform jobs](../studio09/platforms/).
The release adds documentation and evidence to the tested source.
The archives retain the original bytes and build IDs.

| Scope | Inventory | Manifest | Files |
|---|---|---|---:|
| Linux x86-64 desktop, serial and MPI programs, three source archives and four Python wheels | [Primary](../studio09/delivery/inventory.tsv) | [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/SHA256SUMS) | 11 |
| Unsigned Windows x86-64 and Linux ARM64 desktop previews | [Evaluation](../studio09/delivery/previews.tsv) | [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/preview-SHA256SUMS) | 2 |

## Installed checks on Kodiak

[PBS 381450](381450.log.txt) ran [verify.pbs](verify.pbs) at
[`ace5e14fc4a7`](https://github.com/LifeWorks/GROOVE/commit/ace5e14fc4a7eb328b3cb237b0e2f11d05a56c05) with `STAGE=release` and the
absolute path to `target/pbs/379816.bcm11` in `ARCHIVES`. See the
[scheduler receipt](receipts.txt). The log abbreviates local paths.
Original output remains under `target/pbs/381450.bcm11`.

- Checked the product and workflow sources, both manifests, all file sizes
  and hashes, seven versioned guides and fifteen unique download links.
- Ran the [serial example](../../../docs/getting-started.md) in a fresh
  directory. The step 3 continuation through step 10 reproduced the
  uninterrupted result and the eleven reference observations.
- Checked Bash and Fish startup with X11 and OpenGL. The host reported
  unsupported `dead_hamza` Compose entries. The display, key events and
  model operations used in the example completed successfully.
- Opened the [installed example](../../../docs/studio-model-projects.md)
  using `groove studio` and the XTest driver from PBS 379516.
  Saved the checked draft and opened it in `new machine β` with an empty
  executable search path. The original files remained unchanged.
  All 23 files matched the CLI run. The saved model, [counts](../studio09/delivery/copy_numbers_time.csv)
  and [output digests](../studio09/delivery/snapshot.sha256) matched PBS 379516.
- Installed the Linux x86-64 wheel offline into a new CPython 3.12
  environment using the shipped installer. Ran the documented `ModelProject`
  example and matched the [saved JSON](../studio09/delivery/python.json) byte for byte.

![Site c in the restored example during the release check](restored-geometry.png)

## Verify public files

Download all fifteen named assets to an empty directory. The automatically
generated GitHub source snapshots are separate. Keep the two manifests
under their published names. The second is the unchanged preview manifest
with a distinct filename so both sets can share a directory.

| Tagged copy | SHA-256 of the manifest |
|---|---|
| [SHA256SUMS](../studio09/delivery/SHA256SUMS) | `808ccf860b4c746883287c963701408ff725e35f346652139bfae691daaba138` |
| [preview-SHA256SUMS](../studio09/delivery/preview-SHA256SUMS) | `b3c2448709db95de6573dbcfd7c6ac321260f9f2f3b14f37226b9e80c2d4adc9` |

After comparing each manifest with its tagged copy, run these commands
from the directory containing all the downloads.

```bash
sha256sum -c --strict SHA256SUMS
sha256sum -c --strict preview-SHA256SUMS
```

On Kodiak use the same PBS driver with `STAGE=public`, `REVISION` set to
the commit resolved by `git rev-parse 'v0.9.0^{commit}'` and `ARCHIVES` set to
the absolute download directory. This checks the public bytes against
both tagged inventories without repeating the installed simulations.
