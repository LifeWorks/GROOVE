# GROOVE v1.1.0 · Linux distribution record

[Release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.1.0) · [Download guide](github.md) · [Scientific qualification](../../EXPERIMENTS_ACCEPTANCE.md) · [Platform limits](../../../docs/platform-support.md)

The [build](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) supplies the eight [artifacts](../experiments11/artifacts.tsv) verified together in [PBS 382247](../experiments11/382247.log.txt). The [candidate record](https://github.com/LifeWorks/GROOVE/commit/15a8e81b057f944b90cfdd9cdd6815388b1ab0b9) adds test results and documentation. The tag adds release guides and verification records. Read the program revision in `BUILD.txt` or the source revision file. Retain it with each experiment.

The [manifest](../experiments11/SHA256SUMS) has SHA256 `aef08edc4a8c5e311bf4eedef802a6973b33179e0331aa6538d038f1c098adeb`. Use the eight named products and the manifest. GitHub-generated source snapshots have no entry here. Keep optional third-party caches separate.

The [original qualification](../experiments11/qualification/) covers the three rates, nine seeds, 180 output files, native continuation, desktop interaction and notebook. [PBS 382253](../experiments11/382253.log.txt) checked the installed clients. The qualified source and downloads exclude the independent Mac integration, its local installers and all experimental math work. [Issue #744](https://github.com/LifeWorks/GROOVE/issues/744) remains open.

## Installed release check

[PBS 383646](383646.log.txt) ran [the release procedure](verify.pbs) at [`897fc033f75d`](https://github.com/LifeWorks/GROOVE/commit/897fc033f75d4538262695cae2d75268812fa803) on [n100](383646.scheduler.json). It checked the original reviewed sources, all eight file sizes and digests, the nine download links and the citation. The unpacked Serial and Studio archives passed their internal manifests and offline guides (562 and 167 links respectively). The CLI prepared the original nine-seed plan byte for byte without creating a study. A fresh offline CPython 3.12.8 environment installed the distributed wheel and read the saved comparison and all 15 summary rows. The job completed with exit 0. The release commit only adds these receipts and maintenance notes.

## Read back a complete download

Use an empty directory and the original file names. Compare `SHA256SUMS` with the [copy at the tag](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/rust/reports/experiments11/SHA256SUMS) before verifying the files. From that directory on Linux run

```bash
sha256sum -c --strict SHA256SUMS
```

In a clean release checkout, [verify.py](verify.py) takes the absolute directory with all nine files and checks each size, digest and link. [verify.pbs](verify.pbs) runs on Kodiak. Supply `REVISION`, `ARCHIVES` and `STAGE=release` to check the unpacked products, documented preview and installed offline reader. Use `STAGE=public` to compare fresh downloads to the tag. This second pass uses the original installation tests when every archive is identical.
