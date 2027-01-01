# GROOVE v1.1.0 · Linux distribution record

[Release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.1.0) · [Download guide](github.md) · [Scientific qualification](../../EXPERIMENTS_ACCEPTANCE.md) · [Platform limits](../../../docs/platform-support.md)

The [build](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) supplies the eight [artifacts](../experiments11/artifacts.tsv) verified together in [PBS 382247](../experiments11/382247.log.txt). The [candidate record](https://github.com/LifeWorks/GROOVE/commit/15a8e81b057f944b90cfdd9cdd6815388b1ab0b9) adds test results and documentation. The tag adds release guides and verification records. Read the program revision in `BUILD.txt` or the source revision file. Retain it with each experiment.

The [manifest](../experiments11/SHA256SUMS) has SHA256 `aef08edc4a8c5e311bf4eedef802a6973b33179e0331aa6538d038f1c098adeb`. Use the eight named products and the manifest. GitHub-generated source snapshots have no entry here. Keep optional third-party caches separate.

The [original qualification](../experiments11/qualification/) covers the three rates, nine seeds, 180 output files, native continuation, desktop interaction and notebook. [PBS 382253](../experiments11/382253.log.txt) checked the installed clients. The qualified source and downloads exclude the independent Mac integration, its local installers and all experimental math work. [Issue #744](https://github.com/LifeWorks/GROOVE/issues/744) remains open.

## Read back a complete download

Use an empty directory and the original file names. Compare `SHA256SUMS` with the [copy at the tag](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/rust/reports/experiments11/SHA256SUMS) before verifying the files. From that directory on Linux run

```bash
sha256sum -c --strict SHA256SUMS
```

In a clean release checkout, [verify.py](verify.py) takes the absolute directory with all nine files and checks each size, digest and link. [verify.pbs](verify.pbs) runs on Kodiak. Supply `REVISION`, `ARCHIVES` and `STAGE=release` to check the unpacked products, documented preview and installed offline reader. Use `STAGE=public` to compare fresh downloads to the tag. This second pass uses the original installation tests when every archive is identical.
