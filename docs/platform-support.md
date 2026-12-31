# Choose a supported build

[Desktop installation](studio-installation.md) · [Command line](getting-started.md) · [Python](python-installation.md) · [Release notes](../rust/releases/v1.0.0.md)

**For an independent desktop, use Linux x86-64 with X11 and OpenGL.**
For unattended computation use a serial or MPI archive. A Python wheel
is a separate product. A verified wheel does not guarantee a working
graphical session or provide a simulator executable.

Download [GROOVE 1.0.0](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0). Use [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/SHA256SUMS) for
the main files and [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/preview-SHA256SUMS) for unsigned previews.
Match the architecture **of the interpreter**. Wheel names start with
`groove_nerdss-1.0.0-cp310-abi3-`. Only a file listed in your manifest
is available for that build.

| Machine | Wheel tag to look for | Native scope |
|---|---|---|
| Linux x86-64 | `manylinux_2_34_x86_64` on glibc 2.34 or later | [Desktop and solver](studio-installation.md), serial, Open MPI 4 or 5 |
| Linux ARM64 | `manylinux_2_39_aarch64` on glibc 2.39 or later | Unsigned X11 preview |
| Windows x86-64 | `win_amd64` on 64-bit CPython. See [PowerShell](python-installation.md#windows-powershell). | Unsigned wgpu preview |
| macOS Intel | `macosx_10_12_x86_64` | Wheel only. Desktop for host checks only. |
| macOS Apple Silicon | No 1.0.0 wheel. Neither request received a runner. | No Mac desktop distribution |

The full interactive desktop target is Linux x86-64. Hosted systems
separately check a wheel, an extracted CLI, a welcome frame and a model
view. A successful display probe alone does not qualify a workstation.
A ZIP labeled `preview` is an unsigned evaluation build. It includes
`BUILD.txt` and its own checksums. Keep preview programs in their own
folder. Read `BUILD.txt` to identify the source revision and use the
[release notes](../rust/releases/v1.0.0.md) for package selection.
The [1.0.0 platform record](../rust/reports/stable10/platforms/) lists
tested Python versions and the [Windows interaction check](../rust/reports/stable10/windows/).
The Windows and Linux ARM64 previews ran the first project through
export. Both matched the 20 CLI files.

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
