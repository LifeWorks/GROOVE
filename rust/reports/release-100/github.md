GROOVE 1.0.0 brings model editing, simulation, restart, analysis and 3D trajectory playback together in GROOVE Studio. The native Linux desktop includes the serial solver and works offline without Python, Qt or MPI.

**[Download Studio for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-studio-1.0.0-1820bcf9a368-linux-x86_64.tar.gz)** · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/SHA256SUMS) · [Installation guide](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/studio-installation.md) · [Release notes](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/rust/releases/v1.0.0.md)

Verify your archive against its manifest, extract into a new directory and open `bin/groove-studio`. The desktop requires X11 and OpenGL. For a compute node or a terminal, choose the serial or MPI tools below.

## Try the new first project

1. Choose **Create example copy…** and select a new folder. Studio copies the model, molecule template and coordinates together. The same files are available from `groove model example --out workspace`.
2. Press **F4** to check the model. In **Simulation**, retain the coordinates and set seed `123`. Press **F8** to review the settings, then **F9** to run.
3. In **Analysis**, select `A(c)`. Look for **3, 2, 3, 2, 3** at 0.3 µs intervals. Press **F7** to export the CSV, SVG, PNG and provenance record.

![Free c sites in the installed GROOVE Studio example](https://raw.githubusercontent.com/LifeWorks/GROOVE/v1.0.0/rust/reports/stable10/delivery/screens/first/analysis.png)

[Illustrated guide and commands](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/first-project.md) · [Reference CSV](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/rust/reports/stable10/delivery/first/counts.csv) · [Recorded workflow](https://github.com/LifeWorks/GROOVE/tree/v1.0.0/rust/reports/stable10/delivery)

## Upgrading from 0.9.0

- Keep the old installation and back up the complete run directory. A saved model starts a fresh experiment. For a continuation, use the checkpoint and its original input. See [compatibility and backups](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/compatibility-policy.md).
- The solver, random streams, checkpoint format and MPI defaults carry over. The long-run check matched all 40,001 samples across the upgrade. [Qualification report](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/rust/STABLE_RELEASE_ACCEPTANCE.md)
- Use `groove doctor --json` to identify the installed build and optional tools. Record the build and the run settings with your [software citation](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/citing.md).

## Other downloads

| Use | Files |
|---|---|
| [Linux x86-64 command line](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/getting-started.md) | [Serial](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-1820bcf9a368-x86_64-unknown-linux-gnu.tar.gz) · [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-1820bcf9a368-x86_64-unknown-linux-gnu-ompi4.tar.gz) · [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-1820bcf9a368-x86_64-unknown-linux-gnu-ompi5.tar.gz) |
| Offline Rust builds | [Parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-parallel-1820bcf9a368.tar.gz) · [Native Studio source](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-studio-source-1.0.0-1820bcf9a368.tar.gz) |
| [Python installation](https://github.com/LifeWorks/GROOVE/blob/v1.0.0/docs/python-installation.md) | [Python source and installer](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-python-1820bcf9a368.tar.gz) plus a matching wheel |
| Linux Python wheels | [x86-64, glibc 2.34+](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove_nerdss-1.0.0-cp310-abi3-manylinux_2_34_x86_64.whl) · [ARM64, glibc 2.39+](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove_nerdss-1.0.0-cp310-abi3-manylinux_2_39_aarch64.whl) |
| Other Python wheels | [Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove_nerdss-1.0.0-cp310-abi3-win_amd64.whl) · [Intel macOS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove_nerdss-1.0.0-cp310-abi3-macosx_10_12_x86_64.whl) |

Match the MPI archive to the installed Open MPI major version. The base `groove-nerdss` wheel provides `import groove`. Simulation from Python requires a separate solver. See [tested interpreters and platforms](https://github.com/LifeWorks/GROOVE/tree/v1.0.0/rust/reports/stable10/platforms). Intel macOS has a wheel only. Neither Apple Silicon request obtained a runner, so there is no Apple Silicon package in this release.

## Desktop previews

[Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-studio-preview-1.0.0-1820bcf9a368-windows-x86_64.zip) · [Linux ARM64](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/groove-studio-preview-1.0.0-1820bcf9a368-linux-arm64.zip) · [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v1.0.0/preview-SHA256SUMS)

These two unsigned ZIPs are for evaluation. On both hosts the first project matched all 20 command-line output files. The [Windows test](https://github.com/LifeWorks/GROOVE/tree/v1.0.0/rust/reports/stable10/windows) used a software graphics adapter and a small display that clipped the window edges. The exported chart retained its full axes. Full desktop testing covers Linux x86-64.

The 11 main files and two previews preserve the [tested program revision](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53). The release tag adds validation records and documentation. See [release checks](https://github.com/LifeWorks/GROOVE/tree/v1.0.0/rust/reports/release-100) and [changes since v0.9.0](https://github.com/LifeWorks/GROOVE/compare/v0.9.0...v1.0.0).
