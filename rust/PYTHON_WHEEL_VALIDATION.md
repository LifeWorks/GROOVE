# Wheel installation and verification

[Platform matrix](PLATFORM_SUPPORT_MATRIX.md) · [Build inputs](CROSS_PLATFORM_BUILD.md) · [Installer](python/install.py) · [Validation code](python/tests/wheel_smoke.py)

Each interpreter installs the local artifact into its own path containing
a space with `--no-index`. The [probe](python/tests/wheel_smoke.py)
checks the actual interpreter, machine and OS, CPython GIL setting,
module path, extension suffix, version, extras, GPL file, types, Tk source
and agreement between internal wheel tags and the filename. A stale
source checkout cannot satisfy the import check. The second interpreter
must use the same file digest.

The functional probe opens the [existing replay](tests/fixtures/sites/replay/),
finds one saved run, reads counts `3, 2, 3, 2, 3`, checks the box,
changes the step limit in a copy, rechecks both files, and exercises
the missing-file and missing-analysis errors. The base wheel must work
with no provider. It reads the structure of the five-cell example.
Execution in an actual notebook kernel has separate Linux evidence from
[PBS 378516](reports/studio06/profiles/) and [378568](reports/studio06/migration/).

## Pilot history

* [Linux](reports/studio06/platform/) retained the exact wheel digests and
  interpreter observations. The ARM job passed in a workflow with failures
  on unrelated hosts.
* [The first Windows run](reports/studio06/windows/initial/) built its
  artifact but failed while printing log output on a CP1252 stream.
  [The corrected job](reports/studio06/windows/retry/) passed on both
  interpreters. Only the second pilot qualified for A.
* The hosted service [did not assign either original Apple job](reports/studio06/platform/hosts.json).
  Runner ID zero and no executed build steps distinguish this from a
  product failure. The arm64 pilot retry had the same capacity outcome.
  The [Intel retry](reports/studio06/platform/mac-intel/) succeeded on
  macOS 26.7.3 with CPython 3.12.10 and 3.15.3. The two CPU targets
  require independent validation.

An accepted wheel must additionally match the final build SHA and have
an install record for the listed host in that candidate set. A pilot,
an unassigned runner and a binary produced for a different CPU cannot
meet this condition.

## Installed candidate

[PBS 378597](reports/studio06/delivery/378597.log.txt) built the locked
source and exercised one Linux x86-64 wheel with all five available
interpreter installations. [PBS 378602](reports/studio06/delivery/378602.log.txt)
exercised an isolated upgrade and the application profiles.
[The native host checks](reports/studio06/platform-final/) include the
original [PowerShell output](reports/studio06/platform-final/windows/powershell.log.txt).
Keep actual per-host records separate from the aggregate run conclusion.
A cancellation requires a service annotation, zero steps and no assigned
worker to be reported as unavailable. Every included artifact still
needs the full native installation results.
