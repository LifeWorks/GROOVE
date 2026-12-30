# Dependency choices for 0.9.0

| Layer | Choice | Consequence |
|---|---|---|
| Serial CLI | Existing standard-library Rust workspace | Cargo builds offline without a Python interpreter, a registry or MPI. |
| Parallel runners | Existing Rayon, direct Open MPI and rsmpi workspaces | Retain their own lockfiles and vendor process. See [MPI installation](RSMPI_INSTALLATION.md). |
| Editable snapshots | [ModelProject](src/input/editor/project.rs) uses the existing solver parser, JSON codec and standard library | The CLI, PyO3 and Studio read the same files. No Python requirement for native editing. |
| System records | [Python standard library](python/python/groove/model/system.py) for existing records | Keep the pinned provider for object methods and exporters. |
| Python extension | [PyO3](https://pyo3.rs/main/) 0.30.1 in an isolated workspace, [maturin](https://www.maturin.rs/) 1.17.3 for local wheels | Use the Python 3.10 stable ABI and test real installed wheels. The extension is optional. |
| Tables | NumPy, pandas and SciPy at the Python boundary | Python containers follow the reference's conventions. Use the Rust reader for file and numerical semantics. |
| Reference compatibility | [ioNERDSS 2.2.5](https://pypi.org/project/ioNERDSS/2.2.5/) as an explicit optional package | Preserve identity of external classes and avoid copying a large scientific package into the solver. |
| Graphics | Portable native SVG plus optional Matplotlib and separate desktop and movie dependencies | A serial job with no display can still produce a plot. Keep Qt and independent visualization backends out of the essential installation. |

The [native 3D workspace](../docs/studio-trajectory.md) uses the existing
Rust desktop, its bundled fonts and PNG writer. Glow presents the
depth-tested image through OpenGL. An optional wgpu presentation
path uses a separately selected Cargo feature. The Windows preview
selects wgpu on dual-renderer builds and preserves `--renderer glow`. Neither brings
a GUI or Python dependency into the serial solver.

## Choose the smallest working profile

See [the earlier profile inventories](PYTHON_DEPENDENCY_REPORT.md) for context. `desktop` removes the need for the reference GUI,
`movie` uses Pillow and a video encoder, and `simularium` uses the
interchange library and its scientific dependencies. `full` includes
the original provider and its pandas constraint. A user can install only
the base package for [migration](../docs/migration-tool.md).
The [native desktop](studio/Cargo.toml) has an independent lockfile
for eframe, egui_plot and the X11 build. It draws PNG files using
tiny-skia, ab_glyph and png. SVG uses the same layout. The solver
and wheel have no graphical dependency. See [the runtime check](NATIVE_STUDIO_DEPENDENCY_REPORT.md).

## Constraints

The main package and the [upstream package](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml)
declare GPL-3.0-only. Retain notices and exact corresponding source, dependency
licenses and build instructions with the distributed files. PyO3 is
[dual licensed under MIT or Apache-2.0](https://crates.io/crates/pyo3/0.30.1).
Maturin is a build tool. Store third-party wheel and source material for
local offline use separately from the GROOVE binaries. Keep the GROOVE wheels and matching Rust sources together.
Third-party Python wheels stay in separate local caches. The release does
not register a name on PyPI or modify a system installation.

Use Python 3.12.8 on Kodiak for actual trials. The baseline scientific
environment uses [these versions](reports/ionerdss/reference.txt).
The [upstream Simularium issue](https://github.com/JohnsonBiophysicsLab/ionerdss/issues/106)
requires testing a pandas 2 environment. Extra viewers that need a different
NumPy major version belong in their own environment. A wheel's CPython ABI
does not establish portability across libc versions, MPI implementations
or platforms. Keep the release labeled with the tested platform.

## Alternatives evaluated

A pure command wrapper would start a process for every query. Keep process
launch for the simulator, and use the extension for analysis. A second
solver implementation inside the extension would duplicate accepted logic.
For the initial Python boundary, use native vectors and Python container
construction so that the solver has no NumPy build requirement. The
[NumPy Rust bindings](https://docs.rs/numpy/latest/numpy/) remain a separate
choice if actual measurements later warrant them. Source packages retain
their individual dependency locks.
