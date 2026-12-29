# Choose a supported build

[Installation](getting-started.md) · [Python](python-installation.md) · [Validation records](../rust/PYTHON_WHEEL_VALIDATION.md)

Pick the operating system and architecture **of the interpreter** for a
wheel. Look for `groove_nerdss-0.6.0-cp310-abi3-` followed by the matching
platform tag in the [0.6.0 checksums](https://github.com/LifeWorks/GROOVE/releases/download/v0.6.0/SHA256SUMS).
Download the matching file from [GitHub Releases](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0).

| Machine | Python wheel | Solver and desktop |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` for glibc 2.34 or newer. Base tested on CPython 3.10 through 3.14. | Serial and Open MPI 4 or 5 packages. Optional Qt, Tk or Rust viewer with a display. |
| Linux ARM64 | `manylinux_2_39_aarch64` for glibc 2.39 or newer. Base tested on CPython 3.12 and 3.15. | Python extension only. |
| Windows x86-64 | `win_amd64`. Base tested on CPython 3.12 and 3.15. Use [PowerShell](python-installation.md#windows-powershell). | Python extension only. |
| macOS Apple Silicon | No verified wheel in this set. A native machine was unavailable. See the [support matrix](../rust/PLATFORM_SUPPORT_MATRIX.md). | No macOS application package. |
| macOS Intel | `macosx_10_12_x86_64`. Base tested on macOS 26.7.3 with CPython 3.12 and 3.15. Check for a matching file. The tag alone gives no test result on older systems. | No macOS application package. |

Use a normal CPython build with the GIL enabled and a working `venv`
and pip. The ABI floor of 3.10 allows one wheel to work across several
interpreter versions. Only the pairs listed in the matrix were actually
tested. PyPy, free-threaded CPython, musl Linux, Rosetta and Windows on
ARM have no supported wheel in this set. Keep the original filename.
Do not install a Linux wheel directly in Windows.

For a new notebook or full installation the best tested combination is
**Linux x86-64 with CPython 3.12** and a matching local wheelhouse.
Optional scientific dependencies have their own interpreter constraints.
A base wheel reads saved results and edits inputs. Starting a simulation
also requires a separately installed executable. You can do analysis
locally on files copied from [Kodiak](kodiak.md).
