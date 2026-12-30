[**Download GROOVE Studio for Linux x86-64**](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-studio-0.8.0-82a8ae85d594-linux-x86_64.tar.gz) · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/SHA256SUMS) · [3D tutorial](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/studio-trajectory.md)

GROOVE Studio now lets you explore saved simulations in 3D. Click a point on a copy-number curve, inspect the nearest recorded frame and follow a site to its recorded partner. The desktop includes the local solver, reader, example project and offline guides. It requires X11 and OpenGL. Python, Qt, ioNERDSS and MPI are optional.

![GROOVE Studio showing the recorded pair at 0.3 µs and the linked count trace](https://raw.githubusercontent.com/LifeWorks/GROOVE/v0.8.0/rust/reports/studio08/delivery/screens/inspector.png)

## Try a binding event

1. [Verify the download and extract it](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/studio-installation.md) into a new folder. Start `bin/groove-studio`.
2. In **Results**, select a saved run and choose **3D**. For a first run, follow the [five-frame example](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/studio-trajectory.md#follow-a-binding-event) using the bundled replay model and seed 123.
3. At **0.3 µs**, select the linked pair. Under **Export**, choose **Complex** and an unused directory. Compare your [six coordinate rows](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/reports/studio08/delivery/selected/coordinates.csv), [PNG figure](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/reports/studio08/delivery/selected/frame.png) and [view settings](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/reports/studio08/delivery/selected/view.json) with the installed example.

## Changes since 0.7.0

- Play, pause, step and seek through GROOVE PDB snapshots or XYZ frames. Rotate, zoom, pan, fit a complex and filter by species or recorded state.
- Follow native restart segments across a verified shared step. A missing clock gives iteration numbers. Frame times and count times are shown separately.
- Inspect the evidence behind a contact. The viewer distinguishes a recorded empty bond list from missing records and never infers a bond from distance.
- Read adjacent full-width fields in native PDB records. The solver, random sequences, checkpoint format and parallel defaults are unchanged.

For existing runs, preserve the numbered directory, staged model and restart parents. From the desktop folder, use `bin/groove studio --native --trajectory RUN` with the saved run path. Unqualified `groove studio` and `groove gui` still open Qt. Tk and the [Python APIs](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/python-api.md) remain available.

## Other downloads

| Linux x86-64 | Intended use |
|---|---|
| [Serial CLI](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-82a8ae85d594-x86_64-unknown-linux-gnu.tar.gz) | [First simulation and restart](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/getting-started.md) without a display |
| [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-82a8ae85d594-x86_64-unknown-linux-gnu-ompi5.tar.gz) | MPI and hybrid programs for Open MPI 5.0.8 |
| [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-82a8ae85d594-x86_64-unknown-linux-gnu-ompi4.tar.gz) | MPI and hybrid programs for Open MPI 4.1.8 |

| Optional Python wheel | Verified CPython versions |
|---|---|
| [Linux x86-64 · glibc 2.34+](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove_nerdss-0.8.0-cp310-abi3-manylinux_2_34_x86_64.whl) | 3.10 through 3.14 |
| [Linux ARM64 · glibc 2.39+](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove_nerdss-0.8.0-cp310-abi3-manylinux_2_39_aarch64.whl) | 3.12 and 3.15 |
| [Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove_nerdss-0.8.0-cp310-abi3-win_amd64.whl) | 3.12 and 3.15 |
| [macOS Intel](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove_nerdss-0.8.0-cp310-abi3-macosx_10_12_x86_64.whl) | 3.12 and 3.15 |

**Source and installation** · [Native desktop with offline dependencies](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-studio-source-0.8.0-82a8ae85d594.tar.gz) · [Offline parallel build](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-parallel-82a8ae85d594.tar.gz) · [Python source and installer](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-python-2e5bdaeee839.tar.gz)

Choose a wheel for your interpreter and follow the [Python guide](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/docs/python-installation.md). A separate executable is required to launch simulations. Linux x86-64 has the only qualified desktop package. Linux ARM64 and Intel macOS displayed a first OpenGL frame. The Windows host lacked the required OpenGL context. Apple Silicon runners were unavailable. See [platform evidence](https://github.com/LifeWorks/GROOVE/tree/v0.8.0/rust/reports/studio08/platforms).

## Verification

[PBS 379261](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/reports/studio08/jobs/379261.log.txt) verified the installed workflow and every one of 65,536 coordinate rows for 32,768 molecules. PBS 379266 passed 1,123 default tests, with the same 63 opt-in skips. PBS 379274 matched native, CLI, Qt and Python results. The [acceptance report](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) records the 44 retained workflows and their evidence.

The [11 downloads](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/reports/studio08/delivery/inventory.tsv) retain their tested bytes. The executables, Rust source bundles and wheels use [82a8ae85d594](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd). The Python source archive includes a [Qt test correction](https://github.com/LifeWorks/GROOVE/commit/2e5bdaeee8398a691696cd754db54b2b15bbf08f). Some bundled guides still say “candidate” because the files were frozen before publication.

[Release notes](https://github.com/LifeWorks/GROOVE/blob/v0.8.0/rust/releases/v0.8.0.md) · [Installed example](https://github.com/LifeWorks/GROOVE/tree/v0.8.0/rust/reports/studio08/delivery) · [Changes since v0.7.0](https://github.com/LifeWorks/GROOVE/compare/v0.7.0...v0.8.0)
