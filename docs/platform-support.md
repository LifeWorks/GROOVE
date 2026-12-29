# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [Build evidence](../rust/NATIVE_STUDIO_PLATFORM_MATRIX.md)

**For an independent desktop, use Linux x86-64 with X11 and OpenGL.**
For unattended computation use a serial or MPI archive. A Python wheel
is a separate product. A verified wheel does not guarantee a working
graphical session or provide a simulator executable.

For 0.7.0 use only files listed in the matching `SHA256SUMS`.
Find `groove_nerdss-0.7.0-cp310-abi3-` followed by a compatible platform
tag. Match the architecture **of the interpreter**. Look for the
version on [GROOVE Releases](https://github.com/LifeWorks/GROOVE/releases)
when published. Check the supplied inventory before installing a candidate.

| Machine | Wheel selection when present in the build inventory | 0.7.0 desktop and solver distribution |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` on glibc 2.34 or later | Native desktop, serial and Open MPI 4 or 5. Optional Qt or Tk environments. |
| Linux ARM64 | `manylinux_2_39_aarch64` on glibc 2.39 or later | No desktop or MPI archive |
| Windows x86-64 | `win_amd64` on 64-bit CPython. See [PowerShell](python-installation.md#windows-powershell). | No Windows installer |
| macOS Intel | `macosx_10_12_x86_64`, installed on macOS 26.7.3. Earlier systems were not tested. | No application bundle |
| macOS Apple Silicon | A native `arm64` build and actual installation tests are required. Do not substitute an Intel wheel. | No application bundle |

The [candidate checks](../rust/NATIVE_STUDIO_PLATFORM_MATRIX.md)
used CPython 3.10 through 3.14 on Linux x86-64, and 3.12 and 3.15
on Linux ARM64, Intel macOS and Windows x86-64. A first window rendered
on the Intel Mac and Linux ARM64 hosts. Windows passed the Python and
model checks but the hosted display lacked the required OpenGL context.
Only Linux x86-64 has a complete native desktop package.

Use a conventional CPython build with the GIL enabled, `venv` and pip.
The stable ABI floor of 3.10 allows reuse across several interpreters.
Only the tested versions in the platform record are qualified. PyPy,
free-threaded CPython, musl Linux, Rosetta and Windows on ARM are outside
this distribution. Keep original filenames.

For a new notebook or full installation prefer **Linux x86-64 with
CPython 3.12** and a matching local wheelhouse. Scientific components
have their own interpreter constraints. A base wheel reads saved results
and edits inputs. Starting a simulation needs a separate executable.
You can do analysis locally on files copied from [Kodiak](kodiak.md).
