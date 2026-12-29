# GROOVE v0.6.0 release verification

[GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0) ·
[Release notes](../../releases/v0.6.0.md) ·
[Inventory](../studio06/handoff/inventory.tsv) · [SHA256SUMS](../studio06/handoff/SHA256SUMS) ·
[Platform requirements](../studio06/handoff/requirements.tsv)

The release uses the eleven files from
[7297914a8bfa](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e)
and the original checksum manifest. No package was rebuilt or repacked.
The tag includes the [acceptance report](../../STUDIO_FINAL_ACCEPTANCE_REPORT.md),
[publication guides](https://github.com/LifeWorks/GROOVE/commit/1feac430310cf5030d6aef5cf45b16466b44c185)
and this verification record. The local third-party Python cache is separate.

## Installation from the release files

[The release check](verify.pbs) used the guides from
`1feac430310cf5030d6aef5cf45b16466b44c185` as `REVISION` and the absolute
directory `target/pbs/378663.bcm11/packages` under the Studio checkout as
`ARCHIVES`. [Scheduler records](receipts.txt) cover both submissions.
PBS 378683 on rose never reached the script. It was withdrawn after a system
hold. [PBS 378685](378685.log.txt) ran the same script and inputs on zeke
and completed successfully. The log replaces the local checkout path with
`<checkout>`. Both original job records remain available on Kodiak.

- The eleven digests, sizes, original revision and linked manifest agree.
  Six pages refer to v0.6.0. The packaged serial guide and the guide
  prepared from this release both passed their internal link checks.
- The installation example used a fresh prefix and ran the README model.
  Resuming at step 3 reproduced the continuous step 10 checkpoint and
  all [eleven observations](../studio06/delivery/table.csv).
- The Python source installer used only the Linux x86-64 wheel and a clean
  virtual environment. It imported `groove` and reported 0.6.0.

[The installed integration run](../studio06/delivery/) covers MPI, Rayon,
the optional Rust viewer, desktop, migration, notebooks, Python profiles
and 0.5.0 restart compatibility. [The hosted records](../studio06/platform-final/)
cover the other three base wheels and the unavailable Apple Silicon host.
No additional wheel, simulation matrix or performance study is part of publication.
