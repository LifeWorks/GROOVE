# GROOVE 1.2.0 · Multi-column experiment review and export

Review several copy numbers from a completed study without running a new simulation. Select a saved row, trace the counts to individual replicas, then send a portable report to a colleague. You can use a study made with GROOVE 1.1.0 or 1.2.0.

[Illustrated walkthrough](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/docs/experiment-review.md) · [Example notebook](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/docs/examples/experiment-review.ipynb) · [Installation](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/docs/getting-started.md)

## What's new

- **Native Studio.** Open **Experiments → Compare** to select columns, switch curves at the same time point, inspect source tasks and choose which rows to export.
- **Command line.** Run `groove experiment columns study` to list the available headings. Repeat `--column` with `compare` or `export` to select columns in order. Choose a new output directory outside the study.
- **Python and Jupyter.** Open the copied folder with `groove.Experiment("review-multi")`. Use `.review(row=2)` to inspect the second saved row. A complete export includes the column index, sources, tables and SVG plots.

The original primary outcome stays fixed. Extra columns are marked as exploratory. Omitting `--column` retains the original comparison and seven-file export. Keep the study for new selections, logs or continuation. A past single-column export cannot supply other measurements.

## Choose a Linux x86-64 download

Keep the [checksum manifest](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/SHA256SUMS) with your downloads. Install in a new directory.

| Package | When to use it |
|---|---|
| [Serial](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-4109a8ec2c24-x86_64-unknown-linux-gnu.tar.gz) | Command-line simulation and analysis without MPI or Python |
| [Native Studio](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-studio-1.2.0-4109a8ec2c24-linux-x86_64.tar.gz) | Desktop and serial solver with X11, XKB, XCB and OpenGL |
| [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-4109a8ec2c24-x86_64-unknown-linux-gnu-ompi4.tar.gz) or [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-4109a8ec2c24-x86_64-unknown-linux-gnu-ompi5.tar.gz) | Parallel and hybrid programs for the matching 4.1.8 or 5.0.8 runtime |
| [Python wheel](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove_nerdss-1.2.0-cp310-abi3-manylinux_2_34_x86_64.whl) and [source with offline installer](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-python-4109a8ec2c24.tar.gz) | Read saved reports with standard CPython 3.10–3.14 and glibc 2.34 or newer. Notebook dependencies are optional. Install a solver separately to run simulations. |
| [Parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-parallel-4109a8ec2c24.tar.gz) or [Studio source](https://github.com/LifeWorks/GROOVE/releases/download/v1.2.0/groove-studio-source-1.2.0-4109a8ec2c24.tar.gz) | Build offline with vendored Rust dependencies and a local toolchain |

These are the eight verified products from [build 4109a8ec2c24](https://github.com/LifeWorks/GROOVE/commit/4109a8ec2c2420a5204c9c2671dd09a466578719). The enclosed guides retain the candidate wording. SHA256 of `SHA256SUMS` is `9082fe18716a2c079c93efc88af17a8aaeab875383a25ebbd02fceac04b5c7c0`.

## Scientific scope

The reference study used nine existing trajectories. All 135 counts, 45 group estimates and 15 local slopes matched the independent checks. Additional rows and columns do not increase the number of independent replicas. Solver behavior, seed mapping, checkpoint format and MPI defaults are unchanged.

Linux x86-64 remains the reference platform. Apple Silicon stays in Preview because of [numerical and checkpoint differences](https://github.com/LifeWorks/GROOVE/issues/744). There are no macOS downloads in this release.

[Release notes](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/rust/releases/v1.2.0.md) · [Qualification](https://github.com/LifeWorks/GROOVE/blob/v1.2.0/rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md) · [Download verification](https://github.com/LifeWorks/GROOVE/tree/v1.2.0/rust/reports/release-120)
