# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [Release notes](../rust/releases/v0.9.0.md)

**For an independent desktop, use Linux x86-64 with X11 and OpenGL.**
For unattended computation use a serial or MPI archive. A Python wheel
is a separate product. A verified wheel does not guarantee a working
graphical session or provide a simulator executable.

Download the files for your system from [GROOVE v0.9.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0).
Check the primary downloads against [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/SHA256SUMS) and the two unsigned desktop
previews against [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/preview-SHA256SUMS). Match the architecture **of the interpreter**. The prefix is
`groove_nerdss-0.9.0-cp310-abi3-`.

| Machine | Wheel tag to look for | Native scope |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` on glibc 2.34 or later | [Desktop and solver](studio-installation.md), serial, Open MPI 4 or 5 |
| Linux ARM64 | `manylinux_2_39_aarch64` on glibc 2.39 or later | [Unsigned X11 preview](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-preview-0.9.0-1a198898c21f-linux-arm64.zip) |
| Windows x86-64 | `win_amd64` on 64-bit CPython. See [PowerShell](python-installation.md#windows-powershell). | [Unsigned wgpu preview](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-preview-0.9.0-1a198898c21f-windows-x86_64.zip) |
| macOS Intel | [`macosx_10_12_x86_64`](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove_nerdss-0.9.0-cp310-abi3-macosx_10_12_x86_64.whl) | Wheel only. Desktop tested on the build host. |
| macOS Apple Silicon | No verified wheel | No assigned runner for this build |

The full interactive desktop target is Linux x86-64. Hosted systems
separately check a wheel, an extracted CLI, a welcome frame and a model
view. A successful display probe alone does not qualify a workstation.
A ZIP labeled `preview` is an unsigned evaluation build. It includes
`BUILD.txt` and its own checksums. Keep preview programs in their own
folder. The [release notes](../rust/releases/v0.9.0.md) identify the build.
See the [0.9.0 platform records](../rust/reports/studio09/platforms/)
for tested interpreters and display probes.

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
