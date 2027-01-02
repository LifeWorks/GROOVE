# Install Python support offline

**[Download GROOVE 1.2.0 for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0)** · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/SHA256SUMS)

Use files from the same release. Install in a fresh directory to keep your previous version available.

[Python API](python-api.md) · [Command line](cli-reference.md) ·
[Migration](migrating-from-ionerdss.md) · [Dependency decisions](../rust/DEPENDENCY_STRATEGY.md)

The [native desktop](studio-installation.md), solver and `groove analyze` work on their own. Install
the optional wheel for `import groove` and Python data containers.
The distribution is called `groove-nerdss`. Choose a
[verified wheel](platform-support.md) and the `groove-python-*.tar.gz` source and installer
from the [1.2.0 distribution](../rust/releases/v1.2.0.md).
Verify both against `SHA256SUMS`. The [package guide](getting-started.md#choose-a-package)
explains how to identify the build. The [Studio](README.md#groove-studio) tools use the same `groove` import.
There is no GROOVE package upload to PyPI.

## Choose a profile

| Profile | What it adds |
|---|---|
| `base` | [Experiment records](experiments.md#review-bundle), Rust readers, [portable models and System records](studio-model-projects.md), input editing and a launcher. No third-party Python requirements. |
| `analysis` | NumPy, pandas and SciPy for typed data frames, sparse tables and statistics. |
| `plots` | Analysis plus Matplotlib and Seaborn. Supports file output with no display. |
| `notebook` | Plots, ipykernel, nbclient and nbformat. Use an existing Jupyter front end. |
| `compat` | ioNERDSS 2.2.5, its dependencies and pandas 2 for external model objects and numerical modules. |
| `movie` | Pillow and imageio-ffmpeg for PNG, GIF and MP4. |
| `simularium` | Simularium exchange with simulariumio, MDAnalysis, NumPy and pandas 2. |
| `desktop` | Optional [Qt window](studio.md), charts and playback. Requires a display and OpenGL. |
| `full` | Notebook, compatibility, movie, Simularium and desktop profiles together. External viewer hosts and the simulation executable are separate. |

The base installation and the analysis, plots, notebook, movie,
simularium and desktop profiles work independently of ioNERDSS. The
`compat` and `full` profiles intentionally include it. You can keep two
environments if you need both GUI layouts.

Use CPython 3.12 on a compatible x86-64 Linux system to reuse the tested
offline dependency set. The wheel uses the CPython 3.10 stable ABI.
The Kodiak wheel uses `manylinux_2_34_x86_64`.
Choose the file matching your [platform and interpreter](platform-support.md).
The same Linux wheel passed base tests on regular CPython 3.10 through 3.14. Optional profiles and external viewers have separate requirements. The Python installer requires `venv` with pip.
No MPI library, Rust compiler or build frontend is needed to install a
prebuilt wheel.

## Install a local wheel

First verify the distribution against the supplied `SHA256SUMS`.
In these examples the current directory is the unpacked Python source
bundle or the checkout, `../packages` contains only the matching GROOVE wheel, and
`../wheelhouse` holds the third-party wheels. Run within an allocation on
Kodiak. Choose new prefix directories. These examples work in Bash and
Fish when `python3` selects the desired interpreter.

```bash
python3 rust/python/install.py ../packages/groove_nerdss-*.whl ../base-env
../base-env/bin/python -I -c 'import groove; print(groove.__version__)'
```

For notebook work use the smaller standalone profile. For external model
and graphical workflows choose `full` instead. No profile needs activation.

```bash
python3 rust/python/install.py ../packages/groove_nerdss-*.whl ../lab-env --profile notebook --wheelhouse ../wheelhouse
../lab-env/bin/python -I -c 'from groove import Analyzer; print(Analyzer)'
```

The [installer](../rust/python/install.py) creates an isolated environment,
disables package indexes, checks dependencies and writes `install.log` and
`installed.txt` in the prefix. An existing prefix is left alone. For a
different Python build, start with wheels resolved for that interpreter.
Missing-wheel errors identify the unsatisfied distribution. Do not combine
different versions of the reference package in the same environment.

## Windows PowerShell

This example applies only to earlier distributions with a Windows wheel. The 1.2.0 distribution targets Linux x86-64. From the matching earlier checkout or extracted source, use the Windows x86-64 wheel with
a regular 64-bit CPython installation. Keep only your selected wheel in
the adjacent `packages` folder. Choose a fresh installation path.

```powershell
$wheel = Get-Item ..\packages\groove_nerdss-*-win_amd64.whl
python rust/python/install.py $wheel.FullName ..\win-env
& ..\win-env\Scripts\python.exe -IB -c "import groove; print(groove.__version__)"
& ..\win-env\Scripts\python.exe -IB -m groove migrate inspect docs/migration-examples --json
```

A report describes the proposed edits. No script is executed. The Windows
wheel supports Python data work. The packaged Linux simulation executable
requires Linux.

## Run the example

Use the notebook environment above and put the installed CPU package's
`bin` directory on PATH. This example needs two CPU slots and writes to a
new directory beside the checkout.

```fish
../lab-env/bin/python -I docs/examples/replay.py (command -v groove) ../run-from-fish
```

The previous block uses Fish command substitution. In Bash use the following.

```bash
../lab-env/bin/python -I docs/examples/replay.py "$(command -v groove)" ../run-from-bash
```

Open [analysis.ipynb](examples/analysis.ipynb) with the kernel interpreter
`../lab-env/bin/python`. Start in `docs/examples` or set `GROOVE_EXAMPLE_DATA`
to the absolute path of `rust/tests/fixtures/io05`. The example uses the
shipped observations. It should show two tables, the conserved count of
three and a plot. A headless [kernel test](../rust/reports/io05/notebook/)
covers all five cells. An optional GUI needs a display and the native
Tk or Qt platform libraries. For CLI media export set `GROOVE_PYTHON` to
the absolute path of the interpreter with the relevant extra. Use Bash
`export` or Fish `set -x` inside the job.

## Rebuild the wheel

The offline Python source includes PyO3's locked dependencies and the
GPL text. Preserve its directory layout and the two symbolic links.
Supply Rust, Cargo, a linker, Python and the matching maturin 1.17.3
wheel in `../wheelhouse`. Choose an unused build directory.

```bash
sha256sum --check --strict --quiet SHA256SUMS
bash rust/python/build-wheel.sh ../wheelhouse ../fresh-build
```

The result and its digest are under `../fresh-build/wheels`. For the
checked source bundle, the [script](../rust/python/build-wheel.sh)
uses an empty Cargo home and the local vendor directory. A full Git
checkout needs the Rust dependencies prepared separately. In a CPU archive
the installer works with the supplied wheel. Use the matching Python source
archive for a rebuild.

The private Kodiak cache contains 91 third-party wheels including build
and test tools. The source package lists their exact filenames and
hashes in `CP312-WHEELS.sha256` and versions in `CP312-WHEELS.txt`.
On a connected staging system with a compatible interpreter, collect
those exact wheels and verify them before moving the cache to an offline
node. [The original manifest](../rust/reports/io05/environment/SHA256SUMS)
and [encoder digest](../rust/reports/io05/visuals/codec.sha256) are also
in the repository. Keep these downloads separate from GROOVE release files.
For OVITO and PyMOL use [isolated viewer environments](../rust/reports/io05/viewers/).
Do not install OVITO's NumPy 2 environment over this analysis stack.
