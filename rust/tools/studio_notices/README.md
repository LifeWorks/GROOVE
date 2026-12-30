# Desktop repository notices

The [collector](../studio_notices.py) normally copies notices from the
locked Cargo packages. [PBS 379511](../../reports/studio09/jobs/379511.log.txt)
found several macOS crates whose packages omit repository files.
Use the following supplements only for exact MIT packages in
[the source list](sources.tsv). The collector checks the package name,
version, repository, recorded source commit and [file digests](SHA256SUMS).
The same files travel with the offline source. No network lookup at build time.

- `objc2-LICENSE.txt` is the unchanged repository notice for the older
  [objc2 tree](https://github.com/madsmtm/objc2/blob/4fc083f1c6d6784577e38b0ee8dbd344481e2fd2/LICENSE.txt).
  All three corresponding commits identify the same file.
- `objc2-LICENSE.md` is the unchanged licensing note in the three
  [newer pinned trees](https://github.com/madsmtm/objc2/blob/b4167b582b2f75f9a1be75495c41b765344fd03c/LICENSE.md).
  It points to the MIT terms for the listed crates. Keep the earlier
  attribution as well as the project's
  [separately published MIT text](https://github.com/madsmtm/objc2/blob/7ae07cf7fd238026137ace8e62f94a43cab4870a/LICENSE-MIT.txt).
  The latter is a supplemental notice from a later commit.
- `dispatch-cargo.txt` is the exact [dispatch 0.2.0 manifest](https://github.com/SSheldon/rust-dispatch/blob/82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748/Cargo.toml).
  It names Steven Sheldon and declares MIT. That tree has no standalone
  license file. `spdx-MIT.txt` is the unchanged
  [SPDX text](https://github.com/spdx/license-list-data/blob/67703f3a37fea2bb626dd88c4ac8adb7f8113209/text/MIT.txt).
  A generated attribution uses the manifest author, without inventing a year.

The repository note mentions SDK distribution questions. The hosted
workflow installs and checks the Apple builds on their runners. The
Apple desktop ZIP remains a temporary build. No Apple SDK is packaged.
