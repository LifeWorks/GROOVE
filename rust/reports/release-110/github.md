# GROOVE 1.1.0 · Parameter studies and scientific experiment management

Compare several parameter choices without losing the connection between a result, its model and the random stream that produced it. Start from a NERDSS input or a GROOVE project. Preview the model edits and seeds, run independent replicas, and retain the history of every attempt.

[Illustrated nine-task walkthrough](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/docs/experiments-tutorial.md) · [Experiment commands](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/docs/experiments.md) · [Installation](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/docs/getting-started.md)

## What's new

- Use `groove experiment` or open **Experiments** with Alt+8 in native Studio. Freeze named conditions or a single-parameter scan. A PBS example runs the same plan in one allocation.
- Resume pending tasks, retry a failure, continue a native checkpoint or replay a completed task. Attempts stay separate from independent samples.
- Compare a selected copy number column on matching saved grids. Export observations, means, sample SD, SEM, contrasts, eligible local slopes and a vector plot. Use `groove.Experiment` in [Python](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/docs/python-api.md) to read the saved plan and results.

## Choose a Linux x86-64 download

Download the [checksum manifest](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/SHA256SUMS) and the files you need. Keep your previous installation and results. Install in a fresh directory.

| Package | Choose it for |
|---|---|
| [Serial](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-ee2ac44c38bd-x86_64-unknown-linux-gnu.tar.gz) | Command-line simulation and analysis without MPI or Python |
| [Native Studio](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-studio-1.1.0-ee2ac44c38bd-linux-x86_64.tar.gz) | Desktop and serial solver with X11, XKB, XCB and OpenGL |
| [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-ee2ac44c38bd-x86_64-unknown-linux-gnu-ompi4.tar.gz) or [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-ee2ac44c38bd-x86_64-unknown-linux-gnu-ompi5.tar.gz) | Existing parallel programs with the matching 4.1.8 or 5.0.8 runtime |
| [Python wheel](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove_nerdss-1.1.0-cp310-abi3-manylinux_2_34_x86_64.whl) and [offline installer and Python source](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-python-ee2ac44c38bd.tar.gz) | Standard CPython 3.10–3.14 tested, glibc 2.34 or newer. Install a solver separately to run simulations |
| [Parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-parallel-ee2ac44c38bd.tar.gz) or [Studio source](https://github.com/LifeWorks/GROOVE/releases/download/v1.1.0/groove-studio-source-1.1.0-ee2ac44c38bd.tar.gz) | Offline builds with bundled Rust dependencies |

All eight files retain [build ee2ac44c38bd](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37). Their original offline documentation can still refer to the candidate. SHA256 of `SHA256SUMS` is `aef08edc4a8c5e311bf4eedef802a6973b33179e0331aa6538d038f1c098adeb`.

## Scientific scope

Linux x86-64 remains the reference environment. Experiment tasks use local serial processes, including inside PBS. The solver defaults, native restart format, MPI backends and random-number generator are unchanged. The example has three conditions and three replicas each. It demonstrates the workflow without supporting statistical inference.

Apple Silicon remains a restricted Preview with [known numerical and checkpoint differences](https://github.com/LifeWorks/GROOVE/issues/744). No Mac binaries or wheels are distributed here. Keep exact replays in the original environment. In narrow Studio windows, use Alt+8 and widen the window for geometry controls.

[Release notes and known limitations](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/rust/releases/v1.1.0.md) · [Qualification record](https://github.com/LifeWorks/GROOVE/blob/v1.1.0/rust/EXPERIMENTS_ACCEPTANCE.md) · [Installed example and raw data](https://github.com/LifeWorks/GROOVE/tree/v1.1.0/rust/reports/experiments11/qualification)
