[**Download GROOVE Studio for Linux x86-64**](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-studio-0.7.0-9a1c17c726b7-linux-x86_64.tar.gz) · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/SHA256SUMS) · [Illustrated tutorial](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/studio-tutorial.md)

GROOVE Studio now takes an existing NERDSS model from its first edit to a saved figure in one Rust desktop application. The Linux desktop archive includes the serial solver, data reader, example project and offline guides. No Python, Qt, ioNERDSS, MPI or Rust installation is required.

## First run

1. [Verify and extract the desktop archive](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/studio-installation.md) in a new folder on a Linux x86-64 machine with X11 and OpenGL.
2. Open `bin/groove-studio`. Select **Open example model** to explore the bundled files. For an experiment, copy `examples/replay` to a writable project folder.
3. [Edit and check a copy](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/studio-model-editor.md), run a fixed seed, [continue from the checkpoint](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/studio-restart.md) and compare the joined data with the [recorded example](https://github.com/LifeWorks/GROOVE/tree/v0.7.0/rust/reports/studio07/delivery/desktop).

![The installed workbench displaying copy numbers after a checkpoint continuation](https://raw.githubusercontent.com/LifeWorks/GROOVE/v0.7.0/rust/reports/studio07/delivery/desktop/screens/joined-chart.png)

## What changed

- **Model and run controls.** Edit `.inp` and `.mol` files, preview changes and keep a separate checked copy. Run local experiments in the background, monitor progress and logs, stop a job, or replay a recorded seed. Continuing a checkpoint preserves its random stream.
- **Results and analysis.** Browse existing runs, combine consecutive segments and compare independent replicas. Plot time series, distributions and mean curves with sample SD or SEM. Export CSV, SVG and PNG with a record of the source and analysis settings.
- **Existing clients.** Use `groove studio --native` to select the new window. The unqualified `groove studio` and `groove gui` commands still open the optional Qt workbench. Qt retains trajectory playback. The Tk input wizard remains available through `groove gui --tk`. The solver, checkpoint format and MPI defaults are unchanged.

## Other downloads

| Linux x86-64 | Intended use |
|---|---|
| [Serial CLI](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-9a1c17c726b7-x86_64-unknown-linux-gnu.tar.gz) | [First simulation and restart](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/getting-started.md) on a workstation or compute node. No graphical environment required. |
| [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-9a1c17c726b7-x86_64-unknown-linux-gnu-ompi5.tar.gz) | Serial, MPI and hybrid programs for Open MPI 5.0.8. |
| [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-9a1c17c726b7-x86_64-unknown-linux-gnu-ompi4.tar.gz) | The same program set for Open MPI 4.1.8. |

| Optional Python wheel | Verified standard CPython versions |
|---|---|
| [Linux x86-64 · glibc 2.34+](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove_nerdss-0.7.0-cp310-abi3-manylinux_2_34_x86_64.whl) | 3.10 through 3.14 |
| [Linux ARM64 · glibc 2.39+](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove_nerdss-0.7.0-cp310-abi3-manylinux_2_39_aarch64.whl) | 3.12 and 3.15 |
| [Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove_nerdss-0.7.0-cp310-abi3-win_amd64.whl) | 3.12 and 3.15 |
| [Intel macOS](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove_nerdss-0.7.0-cp310-abi3-macosx_10_12_x86_64.whl) | 3.12 and 3.15 |

**Source packages** · [Native desktop with offline dependencies](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-studio-source-0.7.0-9a1c17c726b7.tar.gz) · [Offline parallel build](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-parallel-9a1c17c726b7.tar.gz) · [Python source and installer](https://github.com/LifeWorks/GROOVE/releases/download/v0.7.0/groove-python-9a1c17c726b7.tar.gz)

Use [the Python installation guide](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/python-installation.md) for `import groove`, notebooks and optional components. A wheel provides the Python interface. Launching a simulation needs a separate solver. Specialist compatibility APIs retain the optional ioNERDSS 2.2.5 provider.

## Upgrading from 0.6.0

Keep the previous installation, input snapshots and numbered run directories. Select the new solver in **Simulation**. A 0.6.0 checkpoint continued from step 2 to 4 on the new desktop reproduced the uninterrupted result byte for byte. The [platform table](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/docs/platform-support.md) distinguishes desktop and Python support. Only Linux x86-64 has a complete desktop package. Apple Silicon had no available runner and has no verified build.

## Verification

The [eleven files](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/rust/reports/studio07/handoff/inventory.tsv) match [build 9a1c17c726b7](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9). PBS 378837 exercised the installed desktop, 378853 compared native, CLI, Qt and Python results, and 378876 and 378878 verified the files and manifest. The [acceptance report](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/rust/NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) covers all 29 native operations, 44 retained workflows, 1,115 passing default tests, 63 opt-in skips and known limits.

[Release notes](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/rust/releases/v0.7.0.md) · [Performance and deployment](https://github.com/LifeWorks/GROOVE/blob/v0.7.0/rust/NATIVE_STUDIO_PERFORMANCE_REPORT.md) · [Changes since 0.6.0](https://github.com/LifeWorks/GROOVE/compare/v0.6.0...v0.7.0)
