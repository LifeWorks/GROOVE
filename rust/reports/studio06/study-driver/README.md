# Native batch and the optional Linux study driver

[Issue #684](https://github.com/LifeWorks/GROOVE/issues/684) · [Result](378601.log.txt) · [Probe](probe.pbs) · [Inputs](jobs.tsv) · [Receipt](receipts.tsv)

[The dependency table](../../../STUDIO_INDEPENDENCE_REPORT.md) now separates
the native command from the optional driver. PBS 378601 used the corrected
report at 2d488a40 and the original [product revision](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e).
It checked the archive and internal digests before running the installed
commands.

With an empty PATH, `batch --help` returned success while `study --help`
reported the missing Python interpreter. The latter succeeded as soon as
the single available command was `python3` with isolated mode and the site
module disabled. This test concerns the optional [Linux study driver](../../../tools/groove-study).
Only unused pilot path constants were omitted from the archived probe.
No package file changed for this correction.
