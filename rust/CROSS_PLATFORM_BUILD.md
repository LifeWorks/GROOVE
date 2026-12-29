# Repeatable native wheel builds

[Supported combinations](PLATFORM_SUPPORT_MATRIX.md) · [Probes](PYTHON_WHEEL_VALIDATION.md) · [Workflow](../.github/workflows/studio-wheels.yml) · [User installation](../docs/python-installation.md)

## Interface choice

The [extension workspace](python/Cargo.toml) pins PyO3 0.30.1 and
`abi3-py310`. The [wheel metadata](python/pyproject.toml) selects
[maturin 1.17.3](https://pypi.org/project/maturin/1.17.3/) and
CPython 3.10 or later. [PyO3's build guide](https://pyo3.rs/v0.30.1/building-and-distribution)
and [maturin's binding guide](https://www.maturin.rs/bindings.html)
describe sharing a wheel over several interpreter minors. Use the
[CPython stable ABI](https://docs.python.org/3/c-api/stable.html)
with the GIL enabled. Exclude free-threaded interpreters and PyPy from
this claim. Our tests run a single binary per OS and CPU. They span
3.10, 3.11, 3.12, 3.13, 3.14 and the current
[3.15 stable series](https://devguide.python.org/versions/).
A successful build with 3.12 does not qualify every interpreter.

## Build paths

* Linux x86-64 uses [the PBS builder](pbs/io05_python_package.pbs).
  The full `REVISION` selects a Git archive, including nested Cargo locks,
  license, Tk source and installer. Supply the offline PyO3 vendor tree,
  locked maturin wheel and private third-party cache. Verify the extracted
  manifest, rebuild with an empty Cargo home and use fresh prefixes.
  [The build script](python/build-wheel.sh) requires an actual
  `manylinux_2_34` audit on the EL9 target.
* Hosts absent on Kodiak use [standard public runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
  with [public repository billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions).
  The read-only job is restricted to public repositories. No larger runner,
  registry upload, release or cluster workload is part of this path. GitHub
  [push events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)
  select the pushed commit on the development branch. Change the stage
  marker only at qualification or freeze. Scoped retry markers target a
  failed host. Avoid triggering unrelated builds.
* [The native driver](python/ci_wheel.py) verifies the event SHA, exports
  that Git object, materializes the two repository links for Windows,
  uses Rust 1.100.0 and the same Cargo.lock, records build tool versions,
  builds in release mode and checks the same digest with two interpreter
  installations. Windows uses the MSVC target. Save artifacts immediately
  after the run. Logs, platform identity, run ID, attempt, wheel and digest
  are available for seven days in Actions. Retain independent copies with
  the candidate files.

## Target decisions

Follow the [platform tag specification](https://packaging.python.org/en/latest/specifications/platform-compatibility-tags/),
[maturin distribution guidance](https://www.maturin.rs/distribution.html)
and [PyPA manylinux images](https://github.com/pypa/manylinux).
An ARM host with glibc 2.39 can yield a narrower tag than the x86-64
host with 2.34. Keep that actual baseline. Do not relabel a wheel.
A lower baseline would require an appropriate build environment and
another host test. musllinux needs a separate libc and interpreter,
outside the five selected targets. Prefer separate native Apple builds
for an architecture-specific test. Combining slices as universal2 would
still require exercising both slices and compatible deployment targets.
The GUI prototype, solver and MPI runtimes are not distributed inside
the Python extension.
