# Migrate an ioNERDSS 2.2.5 project

[GROOVE Studio](README.md#groove-studio) · [Installation](getting-started.md)

[Installation profiles](python-installation.md) · [Python API](python-api.md)
· [Command changes](cli-migration.md) · [Compatibility evidence](../rust/IONERDSS_FEATURE_AUDIT.md)

Use [the static migration tool](migration-tool.md) to inspect a script,
notebook or project and write changes to a separate destination.

Start with a copy of one completed run. Keep the original data and
environment until you have compared your table labels, times and selected
molecule types. For many analysis cells, changing the import to
`from groove import Analyzer` is sufficient. Preserve the parent of the
`DATA` directory and use a path if replicate names repeat.

| Existing workflow | GROOVE route | Check before scaling up |
|---|---|---|
| `ionerdss.Analyzer` | `groove.Analyzer` using the analysis profile | `kind="A"` for a selected tracked type, time grids, missing files and selector ambiguity |
| Notebook plots | `study.plot` or `groove.LegacyPlotInterface` with plots or notebook | Verify plotted values. Legacy routing supports a finite set of selectors. |
| `ionerdss.Simulation` | `groove.Simulation` for an editable workspace and launch records | Select the local GROOVE executable explicitly and make seeds part of the experimental design. |
| Compile or install a simulator from Python | `install_nerdss` with a verified local archive, or select the installed binary | No implicit network fetch, compiler or system installation. Keep the archive and its digest. |
| Continue a saved run | `run_restart_simulations` with a new segment name | Native state by default. Select `legacy=True` and keep the paired historical state for supported older runs. |
| JSON objects and external exporters | `groove.load_system` or `groove.system_from_dict` for read-only records in base, original objects with `compat` | Check registry names and coordinates after round-trip. Run `groove check` on exported files. |
| Symbolic equations and ordinary differential equations | `groove.ode` or the original pipeline via `groove` | The original SciPy and object dependencies remain. Use [the equation checks](../rust/reports/io05/numerical/) for the reference case. |
| Optional stochastic method | `groove.gillespie_simulation.simple_gillespie` | Use the corrected adapter for repeats and absorbing states. This method has its own stream. |
| Movies, desktop or interchange | `groove.Trajectory` and [the visualization guide](visualization.md) | Use a new output file. Check physical time against the input. External viewers require their own environment. |

## Differences that can change interpretation

- Multi-type transition matrices must be separated by tracked label.
  [#652](https://github.com/LifeWorks/GROOVE/issues/652) records the upstream
  stacking error. Use the matching label and retain the two distinct output
  schedules. A valid disabled schedule gives an empty history.
- The original launcher can omit an explicit seed. With a fixed default,
  different indices can reproduce the same path. New batches record the
  effective stream and reject duplicate seeds within the batch.
  [Independent replay](../rust/reports/io05/batch/) explains how to
  intentionally repeat an older trajectory.
- The base profile exposes `SystemRecords` through `System` for inspection.
  Select `compat` to preserve upstream class identity and instance methods. Calling its original class
  loader directly can lose data or fail. Use the [GROOVE loader](modeling.md)
  for the verified registry cases. External objects still require ioNERDSS.
- The optional solver adapter handles the [original initialization and
  zero-rate problems](../rust/reports/io05/numerical/). Media adapters
  preserve [sub-second time labels](../rust/reports/io05/visuals/) and
  [late-appearing compositions](../rust/reports/io05/desktop/).
- Direct readers report malformed inputs. An unknown or ambiguous single
  simulation selector is an error. The compatibility list selector skips
  unavailable entries, while ensemble selection is strict.

## Limits of automatic migration

The [sixteen public names](../rust/reports/io05/audit/exports.tsv) are
available with the necessary dependencies. Twelve still require the frozen
implementation. Movie and Simularium functions also have independent
paths alongside the integrated launcher and analysis facade. Direct imports of internal modules, custom widget
subclasses, local plugin paths and scripts with implicit working directories
need individual review. Keep the `ionerdss` namespace for unsupported deep
imports. The [tutorial mapping](../rust/reports/io05/notebook/README.md)
indicates which workflows were exercised. The thirteen upstream notebooks
were not executed verbatim.

Specialized optional components M09 and M10 have no equivalence evidence.
The [matrix](../rust/IONERDSS_FEATURE_MATRIX.tsv) records them explicitly.
An upstream class import does not establish compatibility for every possible
input or for every external plugin.
