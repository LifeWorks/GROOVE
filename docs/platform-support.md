# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [Release notes](../rust/releases/v0.9.0.md)

**For an independent desktop, use Linux x86-64 with X11 and OpenGL.**
For unattended computation use a serial or MPI archive. A Python wheel
is a separate product. A verified wheel does not guarantee a working
graphical session or provide a simulator executable.

Select files from the same 0.9.0 candidate folder and check them against
its `SHA256SUMS`. A platform is available only when its file is in that
manifest. Match the architecture **of the interpreter**. The prefix is
`groove_nerdss-0.9.0-cp310-abi3-`.

| Machine | Wheel tag to look for | Native scope |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` on glibc 2.34 or later | [Desktop and solver](studio-installation.md), serial, Open MPI 4 or 5 |
| Linux ARM64 | `manylinux_2_39_aarch64` on glibc 2.39 or later | X11 desktop evaluation |
| Windows x86-64 | `win_amd64` on 64-bit CPython. See [PowerShell](python-installation.md#windows-powershell). | Windows desktop evaluation with wgpu |
| macOS Intel | `macosx_*_x86_64` | OpenGL desktop evaluation |
| macOS Apple Silicon | `macosx_*_arm64` | Native ARM64 runner required |

The full interactive desktop target is Linux x86-64. Hosted systems
separately check a wheel, an extracted CLI, a welcome frame and a model
view. A successful display probe alone does not qualify a workstation.
A ZIP labeled `preview` is an unsigned evaluation build. It includes
`BUILD.txt` and its own checksums. Keep preview programs in their own
folder. Use the [candidate notes](../rust/releases/v0.9.0.md) to identify
the exact build. The [previous platform evidence](../rust/reports/studio08/platforms/)
applies only to 0.8.0.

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
