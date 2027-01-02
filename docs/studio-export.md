# Save data and figures

For **Experiments → Compare**, [select columns and export from that page](experiment-review.md#open-the-study-in-studio). Review **All saved rows** versus **Only row** separately from the cursor. The table workspace below has different controls.

[Chart controls](studio-plotting.md) · [Tutorial](studio-tutorial.md)

Open **Export** with a table loaded. Check the source path, analysis
method, axis label and selected series. Choose the files to write,
select the rows and enter a **new** directory under an existing parent.
Choose **Export** or F7. A successful message reports the row count
and location. Studio preserves existing folders.

![Export settings for the joined series](../rust/reports/studio07/screenshots/joined-export.png)

| Choice | What is written |
|---|---|
| CSV data | Header and values at the stored precision, independent of the table's decimal display. Times for simulation series are in seconds. |
| SVG vector | Scalable paths, text, labels and markers. Open in a vector editor for journal layout. |
| PNG raster | A newly rendered figure with embedded font rendering. The default width is 1800 pixels. Choose 800–4800 pixels when a different size is needed. |
| Shown curves | Use the current fields for CSV. For an ensemble mean, the CSV also includes SD, SEM and sample size. |
| All columns | Include the complete set of fields in CSV. Image files still show only the chosen traces. |
| Entire table | Use all rows, including observations outside the visible part of a zoomed chart. |
| Selected interval | After applying bounds, include rows within the inclusive limits shown in source units. Review this choice after changing the plot. |

An export of copy numbers can contain `counts.csv`, `counts.svg`,
`counts.png` and `provenance.json`. The JSON records the method, paths,
quantity, row count, units, scale, interval and curve styles. Keep it
beside the figures, source data and run records. It can contain local
file paths. Review paths before sharing a project.

For a wide transition matrix, choose **CSV data** and **All columns**.
Keep the images for a smaller selection of meaningful series. Use a
dedicated graphics program for page layouts, special typography, PDF or
TIFF. The native exporter draws the requested figures directly and
does not rely on capturing the window.

## Verify the tutorial result

[CSV](../rust/reports/studio07/journey/joined/counts.csv) ·
[SVG](../rust/reports/studio07/journey/joined/counts.svg) ·
[PNG](../rust/reports/studio07/journey/joined/counts.png) ·
[Provenance](../rust/reports/studio07/journey/joined/provenance.json)

The seven-row example ends at `0.0000018` seconds. The view shows
1.8 µs. The two free-site curves coincide. Reopen the CSV with
**Results → Open table…** to inspect it without rerunning the simulation.
