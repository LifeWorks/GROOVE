# Using GROOVE Studio without ioNERDSS

[Call paths](STUDIO_DEPENDENCY_AUDIT.md) · [Inventory](STUDIO_DEPENDENCY_MATRIX.tsv) · [Package counts](PYTHON_DEPENDENCY_REPORT.md) · [Acceptance ledger](STUDIO_REMAINING_WORK.md)

## Scope of independence

A user can install the base wheel without any external Python packages.
Use the separate GROOVE executable to start or resume a simulation.
[PBS 378516](reports/studio06/profiles/) tested an edited copy of a model,
two explicitly seeded runs and continuation. Each continued run matched
the direct checkpoint and combined count table. Four fresh environments
exercised base, analysis, plotting and an actual notebook kernel without
the provider distribution or module. The [independent installation
checks](python/tests/studio_profiles.py) examine the environment both
before and after use.

| Installation | What works | What else it uses |
|---|---|---|
| Serial | Input checking, execution, restart, data commands, SVG plots and `groove batch` | No Python, MPI or desktop requirement |
| Optional [study driver](../docs/studies.md) | `groove study` and `groove-study` for recorded segments and job history | Linux and Python 3.9+ standard library. No wheel or ioNERDSS required. |
| Wheel alone | Inventory, edit, discover, analyze, plan, run, resume | CPython and a separate executable for execution |
| analysis | Tables, run data and statistics | NumPy, pandas and SciPy |
| plots / notebook | Charts and interactive analysis | Matplotlib, Seaborn and optional kernel stack |
| movie | Independent saved trajectory images, GIF and MP4 | Pillow and FFmpeg |
| simularium | Interchange in binary and JSON | simulariumio and MDAnalysis |
| desktop | Editor, launcher, plots, exports and playback | Qt, Matplotlib, NumPy, OpenGL and pyqtgraph |
| Native preview | Saved run discovery, selection, plots and CSV/SVG | Rust executable, X11 and OpenGL |
| compat / full | Original public objects and specialized paths | ioNERDSS 2.2.5, pandas 2 and task-specific packages |

## Public names and workflow contracts

At v0.5.0 two of 16 top-level names could run without the provider,
`Analyzer` and `Simulation`. Two additional operations now work in
separate independent installations, `render_trajectory_movie` and
`convert_simularium`. Thus **12 of 16 still require the provider**.
When the provider is present all 14 original identities remain available.
The [existing identity assertions](python/tests/pyapi.py) passed unchanged.
Select `groove.media` or `backend="studio"` on the trajectory methods to
request the local path explicitly in a mixed environment. An absent
specialized input or codec still fails visibly. Retain [the original
renderer](python/python/groove/compat.py) for its specific presentation
and classes. Local rendering intentionally differs in palette and layout.
[Image and exchange evidence](reports/studio06/media/) includes a
corrected label and paired exchange file hashes.

S02 and S03 increase [independent user operations](STUDIO_DEPENDENCY_AUDIT.md)
from 24 to 26 of 36 at the S04 checkpoint. Specialized object, structure,
equation and visualization contracts still use the compatibility package.
The [S07 desktop checks](reports/studio06/desktop/) bring the total to
**27/36**. The remaining rows are M04–08, N01–03 and V06.
[The native explorer](reports/studio06/native/) is another way to
perform a subset of already counted actions. The other eight delivery and integration
contracts include compatibility itself. Preserve all 44 and the original
M09/M10 decisions. These counts are independent of engineering progress.
