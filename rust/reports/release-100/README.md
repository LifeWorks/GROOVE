# GROOVE v1.0.0 release verification

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0) · [Download page text](github.md) · [Release notes](../../releases/v1.0.0.md) · [Qualification](../../STABLE_RELEASE_ACCEPTANCE.md) · [Platforms](../stable10/platforms/)

The release preserves the files built from [`1820bcf9a368aedaa2b65562fa4afd32ddc14c53`](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53).
The [handoff](../stable10/jobs/382003.log.txt), [independent archive check](../stable10/jobs/382004.log.txt)
and [report check](../stable10/jobs/382005.log.txt) are recorded at
[`e1dc77c73f99`](https://github.com/LifeWorks/GROOVE/commit/e1dc77c73f99bf0f37f55824c86ce49d2b993fa3). The tag also includes the
user guides and verification receipts. Use the build ID in `BUILD.txt`
to identify the distributed software. Use `git rev-parse 'v1.0.0^{commit}'`
to identify the repository version.

| Scope | Files | Published manifest | SHA-256 of the manifest |
|---|---:|---|---|
| [Linux x86-64 serial, desktop and MPI, three source archives, four wheels](../stable10/delivery/inventory.tsv) | 11 | [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/SHA256SUMS) | `330142f2991d53572970f32fb25de0c748c02248f10d987c6e44074687e27a0c` |
| [Unsigned Windows x86-64 and Linux ARM64 desktop previews](../stable10/delivery/previews.tsv) | 2 | [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/preview-SHA256SUMS) | `76837b4d5cca4068822246e622bb342b88cb177409370059ec04a40a90f22a80` |

## Installed results

[PBS 382045](382045.log.txt) ran [verify.pbs](verify.pbs) at
[`61627bc4b625`](https://github.com/LifeWorks/GROOVE/commit/61627bc4b625f7e94664e3529f1fb02973629fc4) on Kodiak
with `STAGE=release`. The [scheduler](382045.receipt.txt) recorded exit 0.
The [job record](index.tsv) identifies the queue, host and revision.
The original files are in `target/pbs/382045.bcm11`. Local paths are
abbreviated in the published log.

- Checked the program and qualification source revisions, both manifests,
  all package sizes and digests, eight installation and release pages and
  all 15 asset links. The package guide check resolved 429 local links.
- Installed serial tools into a fresh prefix. Continued the two-molecule
  example from step 3 through step 10. The checkpoint and all 11
  observations matched the uninterrupted run.
- Ran the [first project](../../../docs/first-project.md) from the serial
  package in Bash and Fish and through XTest in the extracted desktop.
  The application received a new home, an empty executable search path
  and X11 with software OpenGL. A pre-existing destination stayed intact.
  All three runs matched the [20 original files](../stable10/delivery/first.tsv)
  and the expected five observations. The test checked CSV seconds, SVG
  microseconds, PNG dimensions and the source recorded for the export.
  The host reported unsupported `dead_hamza` Compose entries. The required
  key events, rendering and export completed.
- Installed the Linux x86-64 Python wheel offline in a fresh CPython 3.12
  environment with the distributed installer. The documented `ModelProject`
  example reproduced the [saved JSON](../stable10/delivery/python.json) exactly.

![Analysis of the installed first project on PBS 382045](analysis.png)

## Check the downloads

For a single download follow the [installation guide](../../../docs/getting-started.md).
For a complete readback download the 15 named assets into an empty
directory, keeping the original filenames. Exclude GitHub's generated
source snapshots. Compare the manifests with [the tagged main copy](../stable10/delivery/SHA256SUMS)
and [the tagged preview copy](../stable10/delivery/preview-SHA256SUMS).
Run both commands in the download directory.

```bash
sha256sum -c --strict SHA256SUMS
sha256sum -c --strict preview-SHA256SUMS
```

On Kodiak, [verify.pbs](verify.pbs) with `STAGE=public`, `REVISION` set
to the resolved tag commit and `ARCHIVES` set to the absolute download
directory checks the public bytes, tag, inventories and links. The
installed checks above apply to files with the same digest.
