# Dependency choices for 0.5.0

| Layer | Choice | Consequence |
|---|---|---|
| Serial CLI | Existing standard-library Rust workspace | Cargo builds offline without a Python interpreter, a registry or MPI. |
| Parallel runners | Existing Rayon, direct Open MPI and rsmpi workspaces | Retain their own lockfiles and vendor process. See [MPI installation](RSMPI_INSTALLATION.md). |
| Python extension | [PyO3](https://pyo3.rs/main/) 0.30.1 in an isolated workspace, [maturin](https://www.maturin.rs/) 1.17.3 for local wheels | Use the Python 3.10 stable ABI and test real installed wheels. The extension is optional. |
| Tables | NumPy, pandas and SciPy at the Python boundary | Python containers follow the reference's conventions. Use the Rust reader for file and numerical semantics. |
| Reference compatibility | [ioNERDSS 2.2.5](https://pypi.org/project/ioNERDSS/2.2.5/) as an explicit optional package | Preserve identity of external classes and avoid copying a large scientific package into the solver. |
| Graphics | Portable native SVG plus optional Matplotlib and separate desktop and movie dependencies | A serial job with no display can still produce a plot. Keep Qt and independent visualization backends out of the essential installation. |

## Constraints

The main package and the [upstream package](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml)
declare GPL-3.0-only. Retain notices and exact corresponding source, dependency
licenses and build instructions with the distributed files. PyO3 is
[dual licensed under MIT or Apache-2.0](https://crates.io/crates/pyo3/0.30.1).
Maturin is a build tool. Store third-party wheel and source material for
local offline use separately from the GROOVE binaries. The GitHub release includes the GROOVE wheel and vendored Rust sources.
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
