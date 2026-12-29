# Plot a series, uncertainty band or histogram

[Analysis](studio-analysis.md) · [Figure export](studio-export.md) · [Keyboard shortcuts](studio-keyboard-shortcuts.md)

1. In **Results**, choose the table and click one or more column
   selectors. Choose **Plot** or Alt+5. **Columns** in Analysis lets you
   change the selection. Right-click a selector to show only that curve.
2. Read the legend and axis units. Hover near a point for the series and
   coordinates. Drag the chart to pan. Use Ctrl and the mouse wheel to
   zoom. **Reset view** restores the full view of the current selection.
3. Use the bounds and **Apply** to restrict the data. Read the units
   beside the bounds. Choose **All rows** to remove that restriction.
4. Open **Style and labels** to change title, axis labels, color and
   line pattern. Labels are annotations. Typing a new unit does not
   convert any values. Use distinct styles when curves overlap.
5. Choose **Export…** to save the figure and the data used to draw it.

![Free-site and bound counts after joining two segments](../rust/reports/studio07/screenshots/joined-chart.png)

For a [replica ensemble](studio-analysis.md), show the mean and select
**Sample SD** or **SEM** to draw the corresponding band. Choose **None**
to hide the band. For a histogram, choose a frame and **Size distribution**
in Results. Each bar counts whole complexes of that size.

![Distribution by recorded complex size](../rust/reports/studio07/screenshots/distribution.png)

## Units, scales and data density

For a time axis in seconds with all absolute times below 0.001 s, Studio
plots in microseconds. The figure and hover labels show µs. The table,
numerical interval controls and CSV retain seconds. For the tutorial,
0.3 µs corresponds to `0.0000003` s. Stored timestamps are used even
when output is sparse.

**Log Y** uses a base-10 scale and requires positive values, including
lower band limits. If a zero count is important, keep the linear scale.
Studio reports an invalid scale instead of silently dropping zeros.
The bar chart uses a linear count axis.

For a long trace the workbench can show a reduced set of points with a
sampling notice. The preview retains endpoints and local extremes.
Inspect full values in the table. Analysis and [export](studio-export.md)
use the original observations, independent of zoom and preview density.
