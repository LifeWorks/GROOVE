# Native figures and scientific export

[Interaction evidence](reports/studio07/explore/README.md) · [Ten exports](reports/studio07/analysis/README.md) · [First-viewer regression](reports/studio07/viewer/)

The desktop uses [egui_plot](studio/src/plot.rs) for interactive inspection.
One transform maps source values to the displayed axes and the offline
[figure](studio/src/figure.rs). The [canvas](studio/src/canvas.rs) writes
vector paths and text to SVG. It renders a separate PNG with tiny-skia and
the bundled font. Default width is 1,800 pixels. The view can show several
count fields, means, individual traces, SD or SEM, size distribution bars
and individual lifetime points. Hover exposes values, and the user can edit
titles, labels, colors, dash patterns and explicit bounds. Switching curves
retains original time order.

| Question | Evidence |
|---|---|
| Did zoom change the data? | PBS 378766 compared the actual chart before and after reset, plus every exported value after zoom, pan and curve changes. |
| Does sampling lose observations? | [PBS 378754](reports/studio07/jobs/378754.log.txt) exercises a 50,000-row series with a single high value. The display reduces long continuous segments by retaining endpoints and extrema per group. CSV retains all rows. Figure bounds use the full selection. |
| Which clock is used? | A seconds-labelled axis whose absolute times are all under 0.001 s uses a scale of 1,000,000 for the visual axis only. The source, CSV, interval controls and SVG data attributes retain seconds. A general imported axis keeps its own label. |
| What does selection mean? | 378762 verifies four rows at the inclusive 0.3–1.2 µs interval and all seven rows for the same series. Full export ignores the screen camera and display sampling. |
| Are sharp reversals preserved? | [378825 and 378828](reports/studio07/reversals/) checked the binary series and both plateaus. Disabling a second dense-line approximation removed visible overshoot while preserving identical CSV, SVG and PNG bytes. |
| Are geometry and labels checked? | 378762 verifies axis text and title, projection of every finite point, the SEM polygon, dashes, frequency bins and decoded PNG pixels on the topmost count curve. The sub-pixel comparison allowance is specific to displayed coordinates. |
| What happens to missing and zero values? | Text, blank or nonfinite cells remain in a full CSV and interrupt plotted segments. Nonpositive log values or lower error limits give [an actionable error](reports/studio07/analysis/log-error.png). No points are replaced to force a log plot. |
| Is the older entry still usable? | [378757](reports/studio07/jobs/378757.log.txt) verifies the original project launch, F6 switching, F7 export to an explicit folder, SVG points, CSV and F5 reload. |

PNG and SVG are generated off screen at the requested resolution. The
on-screen palette may be lightened for a dark background. Figures use
the chosen colors on white. The default font covers the replay labels.
Use an external editor for specialist typefaces, typesetting and PDF
or TIFF production. Every export has a new folder and a JSON record of
the inputs, method, selected fields, scale and interval.
