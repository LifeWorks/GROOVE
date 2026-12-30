# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [Release notes](../rust/releases/v0.8.0.md)

**For an independent desktop, use Linux x86-64 with X11 and OpenGL.**
For unattended computation use a serial or MPI archive. A Python wheel
is a separate product. A verified wheel does not guarantee a working
graphical session or provide a simulator executable.

Choose your file from [GROOVE v0.8.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0)
and check it against [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/SHA256SUMS).
Match the wheel architecture **of the interpreter**.
The prefix is `groove_nerdss-0.8.0-cp310-abi3-`.

| Machine | Compatible wheel tag to look for | Native package scope |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` on glibc 2.34 or later | [Native desktop with 3D](studio-trajectory.md), serial, Open MPI 4 or 5 |
| Linux ARM64 | `manylinux_2_39_aarch64` on glibc 2.39 or later | No desktop or MPI archive |
| Windows x86-64 | `win_amd64` on 64-bit CPython. See [PowerShell](python-installation.md#windows-powershell). | No Windows installer |
| macOS Intel | `macosx_10_12_x86_64` | No application bundle |
| macOS Apple Silicon | No wheel. GitHub did not assign an Apple Silicon runner on either attempt. | No application bundle |

The [0.8.0 inventory](../rust/reports/studio08/delivery/inventory.tsv)
and [individual installation records](../rust/reports/studio08/platforms/)
cover CPython 3.10.4, 3.11.13, 3.12.8, 3.13.0 and 3.14.6 on Linux x86-64.
The Linux ARM64, macOS Intel and Windows x86-64 base wheels passed on
CPython 3.12 and 3.15. Linux ARM64 and macOS Intel also displayed a first
OpenGL frame. The Windows runner could not provide the required OpenGL
context. Only Linux x86-64 completed the installed desktop workflow.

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
