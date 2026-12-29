# Windows x86-64 pilot

[Issue #681](https://github.com/LifeWorks/GROOVE/issues/681) · [Driver](../../../python/ci_wheel.py) · [Checks](../../../python/tests/wheel_smoke.py)

The [first Windows job](https://github.com/LifeWorks/GROOVE/actions/runs/52575373911/job/162678040133)
at [43c756b0](initial/build.json) completed the [MSVC build](initial/maturin.log.txt).
The isolated parent then failed while [printing the log](initial/failure.txt).
The [first wheel](initial/SHA256SUMS.txt) has no installation claim.

[The Windows-only retry](https://github.com/LifeWorks/GROOVE/actions/runs/52576739393/job/162682788066)
at [a1aa089f](retry/build.json) copied the original log bytes to stdout
and checked the subprocess exit code. [Rust version](retry/rustc.log.txt) ·
[Build environment](retry/build-tools.log.txt) · [Maturin output](retry/maturin.log.txt)

[CPython 3.12.10](retry/python-3.12.10.json) and
[3.15.3](retry/python-3.15.3.json) each installed and exercised the
[same CPython 3.10 ABI3 wheel](retry/SHA256SUMS.txt) from separate clean
prefixes. Both verified the native host, platform tags, package contents,
data discovery, five counts, a model edit, error paths and the notebook
example structure. This pilot covers the base Python extension. The
release candidate needs its own record.

Original artifacts are under `target/verify06/initial-windows-52575373911`
and `target/verify06/platform-52576739393`. Checked-in logs normalize line
endings and omit ephemeral workflow housekeeping.
