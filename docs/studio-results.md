# Read existing results

[Projects](studio-projects.md) · [Analysis](studio-analysis.md) · [Export](studio-export.md)

Choose **Open…** and a saved run, its `DATA` directory or a parent of
several runs. Select a run on the left and choose **Results**. You
can inspect the archived files without invoking the solver. The
workbench opens count data when present. **Open table…** also accepts
a numerical table such as a prior CSV export.

Choose **3D…** or press **Alt+7** to inspect [recorded frames](studio-trajectory.md).
Select the run or its continuation. A joined table by itself has no positions.

![Results and column selection](../rust/reports/studio08/guide/results.png)

**Run details** shows the saved metadata when available. Check status,
source path and command before analysis. A completed batch, a continuation
and a joined table serve different purposes. Results without run records
are identified as saved data. They provide no proof of independent
random streams. After new output arrives use **Refresh**. Files from
running, failed or cancelled tasks may contain only part of the series.

| Choose | What to inspect |
|---|---|
| Copy numbers | Time in seconds and individual nonnegative counts. Select fields before plotting or summing. |
| Observables | Saved observables, including signed values. |
| Composition | Whole-complex counts grouped by recorded composition. |
| Complex sizes | Largest and mass-weighted sizes from each histogram frame. |
| Size distribution | Counts of whole complexes by size at the selected frame. |
| Frame and type… | Select a frame, tracked molecule or transition window. Open the matrix or lifetime table. |
| Open table… | Inspect a saved analysis CSV with a numerical first column and a header. |

## Work with a large dataset

* Scroll the grid and filter the column names. Narrow it to **Selected
  columns only** if desired. Change **Decimal places** to adjust display
  precision. Hover a value to inspect its stored representation.
* Click a column name to toggle its curve. Right-click its selector to
  isolate it. F6 advances to another field. **Plot** opens Analysis.
* Enter a range in the units printed beside the controls and choose
  **Apply**. Both bounds are inclusive. **All rows** clears the filter.
  A seconds table retains seconds even when the graph uses microseconds.
* Reads run in the background. Cancel an active scan with Esc. A large
  file operation may finish before cancellation takes effect. Only
  visible rows are drawn, while the entire opened table can still
  require substantial space. Open a closer subdirectory when needed.

If a needed output is absent, inspect the run's actual settings and log.
Use [the CLI tools](analysis.md) for rank reconstruction or a specialized
projection. Do not treat absent measurements as zeros.
