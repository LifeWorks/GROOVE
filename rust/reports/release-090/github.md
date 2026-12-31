GROOVE 0.9.0 lets you take a checked model from one computer to another. Save the edited input, referenced molecule templates, input profile and optional initial coordinates in one portable JSON file. Open it in Studio, the CLI or Python.

**[Download GROOVE Studio for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-0.9.0-1a198898c21f-linux-x86_64.tar.gz)** · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/SHA256SUMS) · [Installation](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/docs/studio-installation.md) · [Release notes](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/rust/releases/v0.9.0.md)

The desktop includes the serial simulator and runs without Python, Qt or MPI. It needs X11 and OpenGL. Verify the archive, extract into a fresh folder and start `bin/groove studio`. Keep the previous installation and your original data.

## Move a model and check the result

1. Open `examples/replay/model.inp`. Change `nItr` from 5 to 7 and press **F4** to check the draft.
2. Press **Alt+J**, include `examples/replay/coords.txt` and save the snapshot. Copy only the JSON to a new location.
3. Open the JSON, review the files and restore into a fresh directory. Press **Alt+G** to inspect template sites, bonds, states and local coordinates.
4. Run with seed `123`. Press **Alt+7** to inspect the recorded trajectory. The [reference time series](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/rust/reports/studio09/delivery/copy_numbers_time.csv) contains seven observations through 1.8 µs.

![The restored model in Studio with site c selected](https://raw.githubusercontent.com/LifeWorks/GROOVE/v0.9.0/rust/reports/studio09/delivery/screens/launch/restored-geometry.png)

[Step-by-step walkthrough](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/docs/studio-model-projects.md) · [Screens and data](https://github.com/LifeWorks/GROOVE/tree/v0.9.0/rust/reports/studio09/delivery) · [Resume an existing run](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/docs/studio-restart.md)

A snapshot starts a new experiment. To resume a simulation, keep the entire run directory and its checkpoint. The solver, random streams, checkpoint format and MPI defaults are unchanged.

## Existing workflows

- `groove studio` prefers the installed native desktop. Use `groove gui` or `groove studio --qt` for Qt and `groove gui --tk` for Tk. Existing seed and coordinate launcher flags retain their Python route.
- `groove model` and Python's `groove.ModelProject` share the Rust model operations. `groove.SystemRecords` reads and reserializes supported ioNERDSS 2.2.5 System records. Original object methods and specialist exporters still require the optional compatibility profile.
- The release files retain the tested build [`1a198898c21f`](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab). Some bundled guides refer to these same files as candidates.

## Other downloads

| Use | Files |
|---|---|
| [Command line](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/docs/getting-started.md) on Linux x86-64 | [Serial](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-1a198898c21f-x86_64-unknown-linux-gnu.tar.gz) · [Open MPI 4](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-1a198898c21f-x86_64-unknown-linux-gnu-ompi4.tar.gz) · [Open MPI 5](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-1a198898c21f-x86_64-unknown-linux-gnu-ompi5.tar.gz) |
| Offline builds | [Parallel source](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-parallel-1a198898c21f.tar.gz) · [Native Studio source](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-source-0.9.0-1a198898c21f.tar.gz) |
| [Python setup](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/docs/python-installation.md) | [Source and installer](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-python-1a198898c21f.tar.gz) plus one matching wheel |
| Linux wheels | [x86-64, glibc 2.34+](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove_nerdss-0.9.0-cp310-abi3-manylinux_2_34_x86_64.whl) · [ARM64, glibc 2.39+](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove_nerdss-0.9.0-cp310-abi3-manylinux_2_39_aarch64.whl) |
| Additional wheels | [Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove_nerdss-0.9.0-cp310-abi3-win_amd64.whl) · [Intel macOS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove_nerdss-0.9.0-cp310-abi3-macosx_10_12_x86_64.whl) |

The base wheel has no third-party Python requirements. A simulation needs the separate executable. See the [tested platforms and CPython versions](https://github.com/LifeWorks/GROOVE/tree/v0.9.0/rust/reports/studio09/platforms). No Apple Silicon runner was assigned. Intel macOS has a wheel only.

## Desktop previews

[Windows x86-64](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-preview-0.9.0-1a198898c21f-windows-x86_64.zip) · [Linux ARM64](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/groove-studio-preview-0.9.0-1a198898c21f-linux-arm64.zip) · [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/preview-SHA256SUMS)

These two unsigned ZIPs are for evaluation. Tests on the respective hosts covered extraction, the launcher, model transfer and rendering the welcome and geometry views. Windows used a Direct3D 12 software adapter. Linux ARM64 used X11 and OpenGL. Full interactive desktop qualification covers Linux x86-64.

[Acceptance results](https://github.com/LifeWorks/GROOVE/blob/v0.9.0/rust/MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md) · [Release checks](https://github.com/LifeWorks/GROOVE/tree/v0.9.0/rust/reports/release-090) · [Platform jobs](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286) · [Changes since v0.8.0](https://github.com/LifeWorks/GROOVE/compare/v0.8.0...v0.9.0)
