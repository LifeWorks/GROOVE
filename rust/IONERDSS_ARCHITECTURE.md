# ioNERDSS integration design

[Source survey](reports/io05/audit/README.md) · [Audit](IONERDSS_FEATURE_AUDIT.md)
· [Architecture](ARCHITECTURE.md) · [Dependencies](DEPENDENCY_STRATEGY.md)

## Responsibilities

| User operation | Shared implementation | Interface responsibility |
|---|---|---|
| Read tables and time windows | The existing Rust readers and formulas | Keep stdout streaming on the CLI. Translate data to arrays, sparse matrices or data frames on demand in Python. |
| Discover runs | Rust directory traversal | Use relative paths to disambiguate duplicate basenames. Preserve upstream traversal order for Python indexing. |
| Compare independent runs | Rust aligned observations and streaming moments | Require identical time grids and field identity. Show the number of replicas, sample deviation and mean. |
| Inspect or edit files | Rust text editing with explicit scope | Separate validation from writing. Preserve unknown input content and the caller's working directory. |
| Run and resume | Existing solver binary plus a common launch plan | Return status, seed, command and output paths. Use an explicit executable for reproducible launches. |
| Python compatibility | A small optional extension and typed Python facade | Load heavy scientific dependencies only for the requested feature. Use the pinned external package for distinct object and graphics ecosystems. |
| Notebook and desktop graphics | Native numerical results plus the appropriate display adapter | Check arrays and actual files. Use a virtual display for desktop event tests. |

The Rust library keeps its installed name and existing source layout.
Expose the reader as a library module in its original directory so that
source links and package source exports continue to resolve. This avoids
a second parser and avoids a new dependency in all four parallel workspaces.

Python analysis calls the extension in-process. Simulation jobs execute the
chosen binary in a dedicated directory. Its working directory, flag parser,
exit status, MPI runtime and log then remain independent of the notebook
kernel. This distinction also permits analysis-only use without a solver
installation.

## Interface decisions

1. Use a separate `rust/python` package and lockfile. Preserve the
   `groove` Python import in a dedicated virtual environment. Never register
   a distribution or replace `ionerdss` in the interpreter.
2. Support existing analysis method names, list and string selectors,
   public metadata and temperature-sensitive caching. Supply the original
   upstream object types where identity and optional plugins matter. Show
   which operations require the external package in the public guides.
3. Preserve [the raw type-label correction](reports/ionerdss/README.md).
   Duplicate streams [#654](https://github.com/LifeWorks/GROOVE/issues/654)
   require a launch-layer fix. Keep native seed 1 as the single-run default.
   The [existing generator](src/math.rs) maps seed 0 to 4357. The launcher
   must compare effective streams before running a batch.
4. Reuse installed launchers and existing file readers for continuations.
   A historical C++ archive and a native checkpoint need distinct handling.
   No path guesses should change an active study or its outputs.
5. Keep an external feature open until its outputs have been exercised.
   Desktop startup alone does not demonstrate plotting. An import alone
   does not demonstrate an interchange format.
