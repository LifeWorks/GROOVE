# GROOVE v1.2.0 · Linux distribution record

[Release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0) · [Downloads](github.md) · [Read-only review tutorial](../../../docs/experiment-review.md) · [Scientific qualification](../../MULTI_COLUMN_REVIEW_ACCEPTANCE.md) · [Platform limits](../../../docs/platform-support.md)

## Identify the release

| Identity | Role |
|---|---|
| [ee2ac44c38bd](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) | The 1.1.0 producer of the archived nine-task study in PBS 382242. |
| [4109a8ec2c24](https://github.com/LifeWorks/GROOVE/commit/4109a8ec2c2420a5204c9c2671dd09a466578719) | The 1.2.0 reader and all [eight products](../review12/artifacts.tsv) collected by [PBS 384544](../review12/384544.log.txt) and checked together in [384545](../review12/384545.log.txt). |
| [056060bc397d](https://github.com/LifeWorks/GROOVE/commit/056060bc397df3fa588d53473718ec58238e0bad) | Candidate sign-off. The [delivery delta](../review12/delivery.tsv) records the evidence and status updates after the program build. |
| `v1.2.0` | Release guides, checks and receipts on top of that sign-off. Resolve the release commit with `git rev-parse 'v1.2.0^{commit}'`. |

Keep the actual producer and analysis revisions with a scientific report. The [reference export](../review12/qualification/cli/review-multi/) records both. The [original acceptance record](../../MULTI_COLUMN_REVIEW_ACCEPTANCE.md) describes the state **before** authorization. Files were neither rebuilt nor repacked for publication. Some offline pages still describe the candidate. Apple Silicon remains a separate Preview under [#744](https://github.com/LifeWorks/GROOVE/issues/744).

The [manifest](../review12/SHA256SUMS) has SHA256 `9082fe18716a2c079c93efc88af17a8aaeab875383a25ebbd02fceac04b5c7c0`. GitHub also generates source snapshots automatically. Only the files named by the manifest are qualified downloads.

## Verify a complete download

Download all eight named files and `SHA256SUMS` into a new directory. Compare the manifest with the [copy at the tag](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/rust/reports/review12/SHA256SUMS). From the download directory on Linux run

```bash
sha256sum -c --strict SHA256SUMS
```

In a clean checkout of the tag, [verify.py](verify.py) accepts the absolute path to the complete download directory. It checks the manifest, each file, the download links, user guides and citation. On Kodiak use [verify.pbs](verify.pbs) with the full `REVISION`, the absolute `ARCHIVES` directory and `STAGE=release` for the installation check or `STAGE=public` for an independent readback of the public downloads against the tag. Use the retained feature reference for the original Kodiak source checks. The released packages read only existing data during these checks.
